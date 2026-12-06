# GPUI Interface Notes (`wiwitool-engine`)

Concise integration notes for connecting the GPUI frontend to `wiwitool-engine`.

## 1. Authoritative Ownership

- `Engine` owns `Workspace`, undo/redo `History`, and `RingLog`.
- Read state via `engine.workspace()`, referencing entities with lightweight copyable IDs (`PaintingId`, `DiscId`).
- Mutate state only through `Engine` methods (or `BatchTx` inside `engine.batch(...)`).

## 2. Real-Time Sliders & Gestures

To update previews live while dragging without flooding the undo stack:

1. `on_mouse_down`: call `engine.begin_gesture()`.
2. `on_mouse_move`: call normal mutators (`set_painting_brightness`, `set_painting_crop`, etc.) — `engine.workspace()` updates immediately at 60fps.
3. `on_mouse_up`: call `engine.commit_gesture()` — collapses the drag into a single undo step (or ignores it if the final value equals the initial value).
4. `Escape` while dragging: call `engine.cancel_gesture()` to restore the initial state cleanly.

## 3. Bulk Actions (`batch`)

For multi-selection edits (e.g. changing ratios or audio channels on N items):

```rust
engine.batch(|tx| {
    for id in selected_ids {
        tx.set_disc_channels(id, AudioChannels::Stereo)?;
    }
    Ok(())
})?;
```

A successful `batch` records a single undo step; returning `Err(...)` rolls back the entire transaction automatically.

## 4. Music Disc Audio Channels (Mono vs. Stereo)

- `MusicDisc::channels` defaults to `AudioChannels::Mono` (recommended by Minecraft so jukeboxes attenuate spatially).
- Configurable per disc (`set_disc_channels`) and in bulk via `batch`. There is intentionally no workspace-level override.
- `set_disc_audio_bytes` decodes MP3/WAV/FLAC/OGG directly in Rust; `set_disc_pcm_audio` accepts pre-decoded PCM (useful on Web/WASM).

## 5. Preview Caching in the UI

- `render_cropped`, `render_painting`, `render_icon`, and `render_disc_item_image` are pure, stateless functions.
- Run them on GPUI background tasks when inputs change and cache the resulting GPU textures in the UI layer.

## 6. Workspace Naming

- `Engine::new(name)` does not generate random project names. The UI is responsible for picking or generating the initial workspace name.

## 7. Topic-Based Logging

- Poll `engine.logs().since(last_seq)` (or filter with `by_topic("paintings" | "music_discs" | "item_frames" | "export" | "save")`) for a UI debug console.
- During background exports, pass a custom `LogSink` to `engine.export_pack(writer, encoder, &mut ui_sink)` to stream progress events to GPUI in real time.

## 8. WASM / Pure-Rust Builds

- Disable `native-vorbis` (`--no-default-features`) to compile the engine in 100% pure Rust without C `libvorbis` dependencies, and supply a custom `OggEncoder` implementation.
