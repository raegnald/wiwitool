//! Wiwitool core engine crate.

pub mod audio;
pub mod colour;
pub mod engine;
pub mod error;
pub mod history;
pub mod image;
pub mod item_frames;
pub mod log;
pub mod music_discs;
pub mod pack;
pub mod paintings;
pub mod perlin;
pub mod save;
pub mod workspace;

#[cfg(feature = "native-vorbis")]
pub use audio::VorbisEncoder;
pub use audio::{AudioChannels, OggEncoder, PcmAudio};
pub use colour::{Hsv, Rgba};
pub use engine::{BatchTx, Engine};
pub use error::EngineError;
pub use history::History;
pub use image::Image;
pub use item_frames::InvisibleItemFramesPack;
pub use log::{LogEntry, LogLevel, LogSink, LogSinkExt, RingLog};
pub use music_discs::{MusicDisc, MusicDiscsPack, render_disc_item_image};
pub use pack::{MinecraftId, Pack, PackContext, PackWriter};
pub use paintings::{
    CropRect, FrameGenerator, Painting, PaintingRatio, PaintingsPack,
    render_cropped, render_frame, render_icon, render_painting,
};
pub use save::{SAVE_FORMAT_VERSION, load_wiwi, save_wiwi};
pub use workspace::{DiscId, PaintingId, Workspace};
