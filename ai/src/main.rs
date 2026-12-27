//! Speech to text in a process of its own. WhatsLight starts it with the first voice message and lets it go some time
//! after the last one, so the memory of the model is only taken while it is needed. A graphics driver that crashes takes
//! only this process with it.
//!
//! `whatslight-ai <model> <device> <threads>` listens. The device is `cpu`, the id of a graphics card or `auto`.
//! `whatslight-ai cards` tells the graphics cards as `[{"id": "0000:65:00.0", "name": "…"}, …]` and ends.
//!
//! A request is a line `{"id": "…", "samples": 480000}` followed by that many samples, little endian 32 bit floats,
//! mono, 16 kHz. The answers are lines: `{"ready": true, "card": "…"}` once the model is there, with the graphics card it
//! runs on or nothing for the processor, `{"id": "…", "from": 0.0, "to": 0.4, "seconds": 26.1}` when it begins with a
//! part, and `{"id": "…", "text": "…", "times": [0, 4, …]}` or `{"error": "…"}`. The times say when each word starts, in
//! tenths of a second. Nothing is written to a file.

mod speech;
mod times;

use std::io::{BufRead, BufReader, Read, Write};

use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Request {
    id: String,
    samples: usize,
}

/// An hour and a half. WhatsLight cuts longer recordings there
const LONGEST: usize = 90 * 60 * speech::RATE;

fn answer(value: Value) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{value}");
    let _ = out.flush();
}

fn read_samples(input: &mut impl Read, count: usize) -> std::io::Result<Vec<f32>> {
    let mut bytes = vec![0; count * 4];
    input.read_exact(&mut bytes)?;
    Ok(bytes.chunks_exact(4).map(|bytes| f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])).collect())
}

fn main() {
    transcribe_cpp::disable_logging();
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let (model, device, threads) = match arguments.as_slice() {
        [what] if what == "cards" => {
            let cards = speech::cards().into_iter().map(|card| json!({ "id": card.id, "name": card.name }));
            return answer(cards.collect());
        }
        [model, device, threads] => (model, device, threads),
        _ => {
            eprintln!("WhatsLight starts this program itself.");
            std::process::exit(2);
        }
    };
    let mut recognizer = match speech::Recognizer::load(model.as_ref(), device, threads.parse().unwrap_or(4)) {
        Ok(recognizer) => recognizer,
        Err(error) => {
            answer(json!({ "error": error }));
            std::process::exit(1);
        }
    };
    answer(json!({ "ready": true, "card": recognizer.device }));

    let mut input = BufReader::new(std::io::stdin().lock());
    let mut line = String::new();
    // The end of the input is the end of the program
    while input.read_line(&mut line).is_ok_and(|length| length > 0) {
        let request: Request = match serde_json::from_str(&line) {
            Ok(request) => request,
            Err(_) => break,
        };
        line.clear();
        if request.samples > LONGEST {
            break;
        }
        let Ok(samples) = read_samples(&mut input, request.samples) else { break };
        let id = request.id;
        let text = recognizer.text(&samples, |from, to, seconds| {
            answer(json!({ "id": id, "from": from, "to": to, "seconds": seconds }));
        });
        answer(match text {
            Ok(heard) => json!({ "id": id, "text": heard.text, "times": heard.times }),
            Err(error) => json!({ "id": id, "error": error }),
        });
    }
}
