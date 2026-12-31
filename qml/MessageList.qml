import QtQuick
import WhatsLight

// Messages one below the other, each kind with what draws it
TimelineView {
    TimelineDelegate { kind: MessageKind.Day; ChipRow {} }
    TimelineDelegate { kind: MessageKind.Unread; ChipRow {} }
    TimelineDelegate { kind: MessageKind.Notice; ChipRow {} }
    TimelineDelegate { kind: MessageKind.Encryption; ChipRow {} }
    TimelineDelegate { kind: MessageKind.Typing; TypingRow {} }
    TimelineDelegate { kind: MessageKind.Text; TextRow {} }
    TimelineDelegate { kind: MessageKind.Image; ImageRow {} }
    TimelineDelegate { kind: MessageKind.Video; ImageRow {} }
    TimelineDelegate { kind: MessageKind.Gif; ImageRow {} }
    TimelineDelegate { kind: MessageKind.VideoNote; VideoNoteRow {} }
    TimelineDelegate { kind: MessageKind.Album; AlbumRow {} }
    TimelineDelegate { kind: MessageKind.Voice; VoiceRow {} }
    TimelineDelegate { kind: MessageKind.Audio; VoiceRow {} }
    TimelineDelegate { kind: MessageKind.Document; DocumentRow {} }
    TimelineDelegate { kind: MessageKind.Sticker; StickerRow {} }
    TimelineDelegate { kind: MessageKind.StickerPack; PackRow {} }
    TimelineDelegate { kind: MessageKind.Location; PlaceRow {} }
    TimelineDelegate { kind: MessageKind.Contact; ContactRow {} }
    TimelineDelegate { kind: MessageKind.Poll; PollRow {} }
    TimelineDelegate { kind: MessageKind.Business; BusinessRow {} }
    TimelineDelegate { kind: MessageKind.Deleted; NoteRow {} }
    TimelineDelegate { kind: MessageKind.Unknown; NoteRow {} }
    TimelineDelegate { kind: MessageKind.Phone; NoteRow {} }
    TimelineDelegate { kind: MessageKind.Call; CallRow {} }
    TimelineDelegate { kind: MessageKind.Event; EventRow {} }
    TimelineDelegate { kind: MessageKind.Invite; InviteRow {} }
    TimelineDelegate { kind: MessageKind.Offer; OfferRow {} }
}
