//! Pure-Rust audio decoding, RMS waveform extraction, and OGG encoding.

use std::io::Cursor;

use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{CODEC_TYPE_NULL, DecoderOptions};
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

use crate::error::EngineError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AudioChannels {
    #[default]
    Mono,
    Stereo,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PcmAudio {
    pub left: Vec<f32>,
    pub right: Option<Vec<f32>>,
    pub sample_rate: u32,
}

impl PcmAudio {
    pub fn new(
        left: Vec<f32>,
        right: Option<Vec<f32>>,
        sample_rate: u32,
    ) -> Result<Self, EngineError> {
        if sample_rate == 0 || left.is_empty() {
            return Err(EngineError::AudioDecode(
                "empty PCM stream or zero sample rate".to_owned(),
            ));
        }

        if let Some(ref r) = right
            && r.len() != left.len()
        {
            return Err(EngineError::AudioDecode(
                "mismatched stereo channel lengths".to_owned(),
            ));
        }

        Ok(Self {
            left,
            right,
            sample_rate,
        })
    }

    pub fn duration_seconds(&self) -> f32 {
        self.left.len() as f32 / self.sample_rate as f32
    }

    pub fn to_mono(&self) -> Vec<f32> {
        let Some(ref right) = self.right else {
            return self.left.clone();
        };

        self.left
            .iter()
            .zip(right.iter())
            .map(|(l, r)| 0.5 * (l + r))
            .collect()
    }

    pub fn to_stereo(&self) -> (Vec<f32>, Vec<f32>) {
        let right = self.right.clone().unwrap_or_else(|| self.left.clone());
        (self.left.clone(), right)
    }

    pub fn trimmed(
        &self,
        start_sec: Option<f32>,
        end_sec: Option<f32>,
    ) -> Self {
        let len = self.left.len();
        let rate = self.sample_rate as f32;

        let start = start_sec
            .map(|s| ((s.max(0.0) * rate) as usize).min(len))
            .unwrap_or(0);
        let end = end_sec
            .map(|e| ((e.max(0.0) * rate) as usize).clamp(start, len))
            .unwrap_or(len);

        let left = self.left[start..end].to_vec();
        let right = self.right.as_ref().map(|r| r[start..end].to_vec());

        Self {
            left,
            right,
            sample_rate: self.sample_rate,
        }
    }

    pub fn compute_waveform(&self, target_hz: u32) -> Vec<f32> {
        if target_hz == 0 || self.sample_rate == 0 || self.left.is_empty() {
            return Vec::new();
        }

        let per_bucket = f64::from(self.sample_rate) / f64::from(target_hz);
        let num_buckets = (self.left.len() as f64 / per_bucket) as usize;
        let mut out = Vec::with_capacity(num_buckets);
        let mut max_rms = 0.0_f32;

        for i in 0..num_buckets {
            let start = (i as f64 * per_bucket) as usize;
            let end =
                (((i + 1) as f64 * per_bucket) as usize).min(self.left.len());
            let rms = bucket_rms(&self.left[start..end]);

            max_rms = max_rms.max(rms);
            out.push(rms);
        }

        if max_rms > 0.0 {
            for val in &mut out {
                *val /= max_rms;
            }
        }

        out
    }
}

fn bucket_rms(slice: &[f32]) -> f32 {
    if slice.is_empty() {
        return 0.0;
    }

    let sum_sq: f32 = slice.iter().map(|s| s * s).sum();
    (sum_sq / slice.len() as f32).sqrt()
}

pub fn decode_audio_bytes(bytes: &[u8]) -> Result<PcmAudio, EngineError> {
    let mss = MediaSourceStream::new(
        Box::new(Cursor::new(bytes.to_vec())),
        Default::default(),
    );

    let probed = symphonia::default::get_probe()
        .format(
            &Hint::new(),
            mss,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .map_err(|err| EngineError::AudioDecode(err.to_string()))?;

    let mut format = probed.format;
    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .ok_or_else(|| {
            EngineError::AudioDecode(
                "no supported audio track found".to_owned(),
            )
        })?;

    let track_id = track.id;
    let sample_rate = track.codec_params.sample_rate.ok_or_else(|| {
        EngineError::AudioDecode("missing sample rate".to_owned())
    })?;
    let channels = track.codec_params.channels.map(|c| c.count()).unwrap_or(1);

    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|err| EngineError::AudioDecode(err.to_string()))?;

    let mut left = Vec::new();
    let mut right = (channels > 1).then(Vec::new);
    let mut sample_buf: Option<SampleBuffer<f32>> = None;

    while let Some(packet) = next_track_packet(&mut *format, track_id)? {
        let decoded = decoder
            .decode(&packet)
            .map_err(|err| EngineError::AudioDecode(err.to_string()))?;

        let spec = *decoded.spec();
        let buf = sample_buf.get_or_insert_with(|| {
            SampleBuffer::new(decoded.capacity() as u64, spec)
        });

        buf.copy_interleaved_ref(decoded);
        push_interleaved(buf.samples(), channels, &mut left, &mut right);
    }

    PcmAudio::new(left, right, sample_rate)
}

fn next_track_packet(
    format: &mut dyn symphonia::core::formats::FormatReader,
    track_id: u32,
) -> Result<Option<symphonia::core::formats::Packet>, EngineError> {
    loop {
        match format.next_packet() {
            Ok(packet) if packet.track_id() == track_id => {
                return Ok(Some(packet));
            }
            Ok(_) => continue,
            Err(SymphoniaError::IoError(err))
                if err.kind() == std::io::ErrorKind::UnexpectedEof =>
            {
                return Ok(None);
            }
            Err(err) => return Err(EngineError::AudioDecode(err.to_string())),
        }
    }
}

fn push_interleaved(
    samples: &[f32],
    channels: usize,
    left: &mut Vec<f32>,
    right: &mut Option<Vec<f32>>,
) {
    let ch = channels.max(1);

    for frame in samples.chunks_exact(ch) {
        left.push(frame[0]);

        if let Some(r) = right.as_mut() {
            r.push(frame[1]);
        }
    }
}

pub trait OggEncoder {
    fn encode(
        &self,
        pcm: &PcmAudio,
        channels: AudioChannels,
    ) -> Result<Vec<u8>, EngineError>;
}

#[cfg(feature = "native-vorbis")]
pub struct VorbisEncoder;

#[cfg(feature = "native-vorbis")]
impl OggEncoder for VorbisEncoder {
    fn encode(
        &self,
        pcm: &PcmAudio,
        channels: AudioChannels,
    ) -> Result<Vec<u8>, EngineError> {
        use std::num::{NonZeroU8, NonZeroU32};

        use vorbis_rs::VorbisEncoderBuilder;

        const CHUNK_SIZE: usize = 4096;

        let rate = NonZeroU32::new(pcm.sample_rate).ok_or_else(|| {
            EngineError::AudioEncode("sample rate must be non-zero".to_owned())
        })?;
        let ch_count = match channels {
            AudioChannels::Mono => 1_u8,
            AudioChannels::Stereo => 2_u8,
        };
        let nz_channels = NonZeroU8::new(ch_count).ok_or_else(|| {
            EngineError::AudioEncode("invalid channel count".to_owned())
        })?;

        let mut out = Vec::new();
        let mut encoder =
            VorbisEncoderBuilder::new(rate, nz_channels, &mut out)
                .map_err(|err| EngineError::AudioEncode(err.to_string()))?
                .build()
                .map_err(|err| EngineError::AudioEncode(err.to_string()))?;

        match channels {
            AudioChannels::Mono => {
                let mono = pcm.to_mono();

                for chunk in mono.chunks(CHUNK_SIZE) {
                    encoder.encode_audio_block([chunk]).map_err(|err| {
                        EngineError::AudioEncode(err.to_string())
                    })?;
                }
            }
            AudioChannels::Stereo => {
                let (left, right) = pcm.to_stereo();

                for (l, r) in
                    left.chunks(CHUNK_SIZE).zip(right.chunks(CHUNK_SIZE))
                {
                    encoder.encode_audio_block([l, r]).map_err(|err| {
                        EngineError::AudioEncode(err.to_string())
                    })?;
                }
            }
        }

        encoder
            .finish()
            .map_err(|err| EngineError::AudioEncode(err.to_string()))?;

        Ok(out)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    fn sine_pcm(sample_rate: u32, seconds: f32, stereo: bool) -> PcmAudio {
        let len = (sample_rate as f32 * seconds) as usize;
        let left: Vec<f32> = (0..len)
            .map(|i| {
                (i as f32 * 440.0 * 2.0 * std::f32::consts::PI
                    / sample_rate as f32)
                    .sin()
                    * 0.5
            })
            .collect();
        let right = stereo.then(|| left.iter().map(|s| -s).collect());

        PcmAudio::new(left, right, sample_rate).unwrap()
    }

    #[test]
    fn waveform_is_normalized_and_zero_for_silence() {
        let pcm = sine_pcm(44100, 0.5, false);
        let wave = pcm.compute_waveform(100);

        assert!(!wave.is_empty());
        assert!(wave.iter().all(|v| (0.0..=1.0).contains(v)));
        assert!(wave.iter().copied().fold(0.0_f32, f32::max) > 0.99);

        let silent = PcmAudio::new(vec![0.0; 4410], None, 44100).unwrap();

        assert!(silent.compute_waveform(100).iter().all(|&v| v == 0.0));
    }

    #[test]
    fn to_mono_and_trimmed_preserve_expected_properties() {
        let pcm = PcmAudio::new(
            vec![1.0, 0.5, 0.0, 0.5],
            Some(vec![0.0, 0.5, 1.0, 0.5]),
            4,
        )
        .unwrap();

        assert_eq!(pcm.to_mono(), vec![0.5, 0.5, 0.5, 0.5]);

        let trimmed = pcm.trimmed(Some(0.25), Some(0.75));

        assert_eq!(trimmed.left.len(), 2);
        assert!((trimmed.duration_seconds() - 0.5).abs() < 0.01);
    }

    #[cfg(feature = "native-vorbis")]
    #[test]
    fn vorbis_encoder_produces_decodable_ogg_for_mono_and_stereo() {
        let encoder = VorbisEncoder;

        for channels in [AudioChannels::Mono, AudioChannels::Stereo] {
            let pcm = sine_pcm(44100, 0.5, true);
            let ogg = encoder.encode(&pcm, channels).unwrap();
            let decoded = decode_audio_bytes(&ogg).unwrap();

            assert_eq!(decoded.sample_rate, 44100);
            assert!((decoded.duration_seconds() - 0.5).abs() < 0.1);
        }
    }
}
