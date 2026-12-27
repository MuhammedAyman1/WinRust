//! The cover of the track that plays, for the day panel of the islands style: its bytes as the player hands them over.
use std::sync::Mutex;
use windows::Media::Control::GlobalSystemMediaTransportControlsSessionMediaProperties as Properties;

/// The track it belongs to, and the picture's file (empty: the track has none).
static COVER: Mutex<(String, Vec<u8>)> = Mutex::new((String::new(), Vec::new()));
const MAX: u64 = 8 * 1024 * 1024;

/// Asks for the cover of `track` until there is one (players often name the track first); only that style shows it.
pub(super) fn read(of: &Properties, track: String) {
    if !crate::style().islands() || COVER.lock().unwrap().0 == track {
        return;
    }
    let bytes = bytes(of).unwrap_or_default();
    let name = if bytes.is_empty() { format!("{track}|") } else { track };
    *COVER.lock().unwrap() = (name, bytes);
}

/// `track` has no cover to ask for.
pub(super) fn none(track: String) {
    let mut c = COVER.lock().unwrap();
    if c.0 != track { *c = (track, Vec::new()); }
}

fn bytes(of: &Properties) -> windows::core::Result<Vec<u8>> {
    let stream = of.Thumbnail()?.OpenReadAsync()?.join()?;
    let size = stream.Size()?.min(MAX) as u32;
    let reader = windows::Storage::Streams::DataReader::CreateDataReader(&stream)?;
    let mut v = vec![0; reader.LoadAsync(size)?.join()? as usize];
    reader.ReadBytes(&mut v)?;
    Ok(v)
}

/// Calls `f` with the cover's bytes when it belongs to `track` and is another one than `have`.
pub(crate) fn changed(have: &str, f: impl FnOnce(&str, &[u8])) {
    let c = COVER.lock().unwrap();
    if c.0 != have { f(&c.0, &c.1); }
}
