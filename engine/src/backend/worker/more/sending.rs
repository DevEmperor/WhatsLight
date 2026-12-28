//! Files that go out together: each with its own caption, pictures and videos as one album. And files that are too
//! large to hold in memory.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

use super::*;
use crate::more::FileSet;

/// WhatsApp takes no larger files.
const LARGEST: u64 = 2 << 30;
/// Files above this size are read and encrypted piece by piece.
const LARGE: u64 = 48 << 20;

/// The key of an album's first message, once WhatsApp has it.
pub(in crate::backend::worker) type Album = Arc<OnceLock<wa::MessageKey>>;

impl Worker {
    pub(super) fn send_set(&mut self, set: FileSet) {
        let FileSet { chat, files, documents, view_once, mut quoting } = set;
        let refusal = if self.blocklist.contains(&self.canonical_str(&chat)) {
            Some(Refusal::Blocked)
        } else {
            self.connected_client().is_none().then_some(Refusal::Offline)
        };
        if let Some(refusal) = refusal {
            let caption = files.iter().find_map(|file| file.caption.clone());
            let paths = files.into_iter().map(|file| file.path).collect();
            return self.refuse(chat, quoting, Unsent::Files { paths, documents, view_once, caption }, refusal);
        }
        if !documents && !view_once && files.len() > 1 && !files.iter().any(|file| file.gif) {
            let kinds: Vec<_> = files.iter().map(|file| mime_guess2::from_path(&file.path).first_or_octet_stream()).collect();
            let pictures = kinds.iter().filter(|mime| mime.type_() == "image" && mime.subtype() != "gif").count();
            let videos = kinds.iter().filter(|mime| whatsapp_video_mime(mime.essence_str())).count();
            if pictures + videos == files.len() {
                self.more.album = self.start_album(&chat, pictures as u32, videos as u32);
            }
        }
        for file in files {
            let options = FileSendOptions { documents, view_once, gif: file.gif, note: file.note };
            self.send_files(chat.clone(), vec![file.path], options, file.caption, file.mentions, quoting.take());
        }
        self.more.album = None;
    }

    /// Announces how many pictures and videos follow. They name this message, so the other side shows them as one album.
    /// Without it they arrive one by one.
    fn start_album(&mut self, chat: &ChatId, pictures: u32, videos: u32) -> Option<Album> {
        let client = self.connected_client()?;
        let jid = Self::jid_of(chat).filter(|jid| !jid.is_newsletter())?;
        let mut message = wa::Message::default();
        message.album_message = MessageField::some({
            let mut album = wa::message::AlbumMessage::default();
            album.expected_image_count = Some(pictures);
            album.expected_video_count = Some(videos);
            album
        });
        let expiration = self.apply_ephemeral(chat, &mut message);
        let (previous, turn) = self.send_turn(chat);
        let album = Album::default();
        let key = album.clone();
        let chat = chat.clone();
        tokio::spawn(async move {
            if let Some(previous) = previous {
                let _ = previous.await;
            }
            let id = client.generate_message_id();
            let mut options = SendOptions::default().with_message_id(id.clone());
            if let Some(expiration) = expiration {
                options = options.with_ephemeral_expiration(expiration);
            }
            match client.send(whatsapp_rust::SendRequest::new(&jid, message).with_options(options)).await {
                Ok(_) => {
                    let mut parent = wa::MessageKey::default();
                    parent.remote_jid = Some(chat);
                    parent.from_me = Some(true);
                    parent.id = Some(id.into_string());
                    let _ = key.set(parent);
                }
                Err(error) => log::warn!("could not start an album, its pictures go one by one: {error}"),
            }
            drop(turn);
        });
        Some(album)
    }
}

/// Notes in an encoded picture or video which album it belongs to.
pub(in crate::backend::worker) fn join_album(row: &mut Message, raw: Vec<u8>, album: Option<&Album>) -> Vec<u8> {
    let Some(parent) = album.and_then(|album| album.get()) else { return raw };
    let Ok(mut message) = wa::Message::decode_from_slice(&raw) else { return raw };
    let mut context = message.message_context_info.take().unwrap_or_default();
    context.message_association = MessageField::some({
        let mut association = wa::MessageAssociation::default();
        association.association_type = Some(wa::message_association::AssociationType::MEDIA_ALBUM);
        association.parent_message_key = MessageField::some(parent.clone());
        association
    });
    message.message_context_info = MessageField::some(context);
    if let Some(media) = row.content.media_mut() {
        media.album.clone_from(&parent.id);
    }
    message.encode_to_vec()
}

/// Turns a prepared video into a round video message, which travels in a field of its own.
pub(in crate::backend::worker) fn make_note(prepared: &mut Prepared) {
    if let Some(video) = prepared.message.video_message.take() {
        prepared.message.ptv_message = MessageField::some(video);
    }
    if let Content::Video { note, .. } = &mut prepared.content {
        *note = true;
    }
}

/// A part of an album goes out wrapped. The archive keeps it plain, so everything else can read it like any picture.
pub(in crate::backend::worker) fn as_sent(mut message: wa::Message) -> wa::Message {
    use wa::message_association::AssociationType::MEDIA_ALBUM;
    if message.associated_child_message.is_set() {
        return message;
    }
    let parent = message
        .message_context_info
        .as_option_mut()
        .filter(|context| {
            context.message_association.as_option().is_some_and(|known| known.association_type == Some(MEDIA_ALBUM))
        })
        .and_then(|context| context.message_association.take())
        .and_then(|mut association| association.parent_message_key.take());
    match parent {
        Some(parent) => whatsapp_rust::wacore::proto_helpers::wrap_as_album_child(message, parent),
        None => message,
    }
}

/// The encrypted copy of a file on the disk while it goes out.
struct Sealed {
    path: PathBuf,
    length: u64,
    progress: Arc<std::sync::Mutex<Progress>>,
    gate: UploadGate,
}

impl Drop for Sealed {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

impl whatsapp_rust::wacore::upload::UploadSource for Sealed {
    fn len(&self) -> u64 {
        self.length
    }

    fn reader_from(&self, offset: u64) -> io::Result<Box<dyn io::Read + Send>> {
        let mut file = std::fs::File::open(&self.path)?;
        io::Seek::seek(&mut file, io::SeekFrom::Start(offset))?;
        Ok(Box::new(SealedReader {
            file,
            position: offset,
            length: self.length,
            progress: Arc::clone(&self.progress),
            gate: self.gate.clone(),
        }))
    }
}

struct SealedReader {
    file: std::fs::File,
    position: u64,
    length: u64,
    progress: Arc<std::sync::Mutex<Progress>>,
    gate: UploadGate,
}

impl io::Read for SealedReader {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if self.gate.is_cancelled() {
            return Err(io::Error::other(UPLOAD_CANCELLED));
        }
        let count = self.file.read(buffer)?;
        self.position += count as u64;
        self.progress.lock().unwrap_or_else(std::sync::PoisonError::into_inner).report(self.position, self.length);
        Ok(count)
    }
}

/// The size of a file that has to go out piece by piece.
pub(in crate::backend::worker) fn large(path: &Path) -> Result<Option<u64>, String> {
    let size = std::fs::metadata(path).map_err(|error| format!("{}: {error}", path.display()))?.len();
    if size > LARGEST {
        return Err("WhatsApp takes files up to 2 GB".to_owned());
    }
    Ok((size > LARGE).then_some(size))
}

/// Like `prepare_media` and `prepare_document`, for a file that never is in memory as a whole. The bytes stay empty, the
/// caller copies the file.
pub(in crate::backend::worker) async fn prepare_large(
    client: &Client,
    path: &Path,
    size: u64,
    cache: &Path,
    document: bool,
    uploading: &Uploading,
) -> Result<Prepared, String> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let mime = mime_guess2::from_path(path).first_or_octet_stream().to_string();
    let video = !document && whatsapp_video_mime(&mime);
    let kind = if video { MediaType::Video } else { MediaType::Document };
    let name = path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_else(|| "file".to_owned());

    let source = path.to_owned();
    let sealed = cache.join(format!("sending-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    let (progress, gate) = (Arc::clone(&uploading.progress), uploading.gate.clone());
    std::fs::create_dir_all(cache).map_err(|error| error.to_string())?;
    let (sealed, info, poster) = tokio::task::spawn_blocking(move || {
        let mut sealed = Sealed { path: sealed, length: 0, progress, gate };
        let reader = io::BufReader::new(std::fs::File::open(&source).map_err(|error| error.to_string())?);
        let writer = io::BufWriter::new(std::fs::File::create(&sealed.path).map_err(|error| error.to_string())?);
        let info = whatsapp_rust::wacore::upload::encrypt_media_streaming(reader, writer, kind)
            .map_err(|error| error.to_string())?;
        sealed.length = std::fs::metadata(&sealed.path).map_err(|error| error.to_string())?.len();
        let poster = video.then(|| crate::animation::poster_of(&source)).flatten();
        Ok::<_, String>((sealed, info, poster))
    })
    .await
    .map_err(|error| error.to_string())??;
    if uploading.cancelled() {
        return Err(UPLOAD_CANCELLED.to_owned());
    }
    let upload = client.upload_stream(sealed, info, kind).await.map_err(|error| error.to_string())?;

    if !video {
        let options = DocumentOptions::default()
            .with_mimetype(mime.clone())
            .with_file_name(name.clone())
            .with_title(name.clone());
        return Ok(Prepared {
            message: document_message(upload, options),
            content: Content::Document {
                media: media(Some(&mime), Some(size), None, None),
                file_name: name.clone(),
                caption: None,
                pages: None,
            },
            thumbnail: None,
            bytes: Vec::new(),
            mime,
            file_name: Some(name),
        });
    }
    let thumbnail = poster
        .as_ref()
        .and_then(|poster| poster.picture.clone())
        .and_then(|picture| thumbnail_jpeg(&image::DynamicImage::ImageRgb8(picture)));
    let seconds = poster.as_ref().map(|poster| poster.seconds);
    let (width, height) = poster.as_ref().map(|poster| (poster.width, poster.height)).unzip();
    let mut options = VideoOptions::default().with_mimetype(mime.clone()).with_gif_playback(false);
    options.jpeg_thumbnail = thumbnail.clone().map(Into::into);
    options.duration_seconds = seconds;
    let mut message = video_message(upload, options);
    if let Some(video) = message.video_message.as_option_mut() {
        video.width = width;
        video.height = height;
    }
    Ok(Prepared {
        message,
        content: Content::Video {
            caption: None,
            media: media(Some(&mime), Some(size), width, height),
            seconds,
            gif: false,
            note: false,
        },
        thumbnail,
        bytes: Vec::new(),
        mime,
        file_name: Some(name),
    })
}
