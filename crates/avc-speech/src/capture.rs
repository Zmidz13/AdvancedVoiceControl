use anyhow::{Context, Result};
use cpal::{
    SampleFormat, Stream, StreamConfig,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use parking_lot::Mutex;
use std::sync::Arc;

pub struct CaptureSession {
    stream: Option<Stream>,
    samples: Arc<Mutex<Vec<f32>>>,
    source_rate: u32,
}

impl CaptureSession {
    /// Opens the microphone only for the lifetime of this session.
    pub fn start(preferred_device: &str) -> Result<Self> {
        let host = cpal::default_host();
        let device = if preferred_device.trim().is_empty() {
            host.default_input_device()
        } else {
            host.input_devices()?
                .find(|candidate| candidate.to_string().eq_ignore_ascii_case(preferred_device))
                .or_else(|| host.default_input_device())
        }
        .context("No input microphone was found.")?;
        let supported = device
            .default_input_config()
            .context("The microphone has no default input format.")?;
        let sample_format = supported.sample_format();
        let config: StreamConfig = supported.into();
        let channels = config.channels as usize;
        let source_rate = config.sample_rate;
        let samples = Arc::new(Mutex::new(Vec::new()));
        let target = samples.clone();
        let on_error = |error| tracing::error!("Audio capture stream failed: {error}");

        let stream = match sample_format {
            SampleFormat::F32 => device.build_input_stream(
                config,
                move |data: &[f32], _| append_mono(data, channels, &target),
                on_error,
                None,
            )?,
            SampleFormat::I16 => device.build_input_stream(
                config,
                move |data: &[i16], _| {
                    let converted: Vec<f32> =
                        data.iter().map(|sample| *sample as f32 / 32768.0).collect();
                    append_mono(&converted, channels, &target);
                },
                on_error,
                None,
            )?,
            SampleFormat::U16 => device.build_input_stream(
                config,
                move |data: &[u16], _| {
                    let converted: Vec<f32> = data
                        .iter()
                        .map(|sample| (*sample as f32 - 32768.0) / 32768.0)
                        .collect();
                    append_mono(&converted, channels, &target);
                },
                on_error,
                None,
            )?,
            other => anyhow::bail!("Unsupported microphone sample format: {other:?}"),
        };
        stream
            .play()
            .context("Could not start microphone capture.")?;
        tracing::info!(device = %device.to_string(), source_rate, channels, "Push-to-talk microphone opened");
        Ok(Self {
            stream: Some(stream),
            samples,
            source_rate,
        })
    }

    /// Stops the stream before returning mono 16 kHz samples for Whisper.
    pub fn finish(mut self) -> Vec<f32> {
        self.stream.take();
        let samples = std::mem::take(&mut *self.samples.lock());
        resample_linear(&samples, self.source_rate, 16_000)
    }
}

fn append_mono(data: &[f32], channels: usize, output: &Arc<Mutex<Vec<f32>>>) {
    if channels == 0 {
        return;
    }
    let mut buffer = output.lock();
    for frame in data.chunks(channels) {
        let mean = frame.iter().sum::<f32>() / frame.len() as f32;
        buffer.push(mean);
    }
}

fn resample_linear(input: &[f32], source_rate: u32, target_rate: u32) -> Vec<f32> {
    if input.is_empty() || source_rate == target_rate {
        return input.to_vec();
    }
    let output_len =
        ((input.len() as f64) * target_rate as f64 / source_rate as f64).ceil() as usize;
    (0..output_len)
        .map(|index| {
            let position = index as f64 * source_rate as f64 / target_rate as f64;
            let left = (position.floor() as usize).min(input.len() - 1);
            let right = (left + 1).min(input.len() - 1);
            let fraction = (position - left as f64) as f32;
            input[left] * (1.0 - fraction) + input[right] * fraction
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resampling_preserves_duration_approximately() {
        let input = vec![0.25; 48_000];
        let output = resample_linear(&input, 48_000, 16_000);
        assert_eq!(output.len(), 16_000);
        assert!((output[500] - 0.25).abs() < 0.0001);
    }
}
