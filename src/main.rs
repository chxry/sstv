use hound::{SampleFormat, WavSpec, WavWriter};
use image::{ImageReader, imageops};
use std::f64::consts::PI;
use std::fs::File;
use std::io::{BufWriter, Seek, Write};

fn main() {
    let img = ImageReader::open("test.png").unwrap().decode().unwrap();
    let img = imageops::resize(&img, 320, 256, imageops::FilterType::Nearest);

    let mut encoder = Encoder::new();

    // let (vis,d) = (44, 0.4576);
    let (vis, d) = (40, 0.2288);
    encoder.write_header(vis);

    for y in 0..256 {
        encoder.write_tone(4.862, 1200.0);
        encoder.write_tone(0.572, 1500.0);

        for i in [1, 2, 0] {
            for x in 0..320 {
                encoder.write_tone(d, to_freq(img.get_pixel(x, y)[i]));
            }
            encoder.write_tone(0.572, 1500.0);
        }
    }

    encoder.wav.finalize().unwrap();
}

struct Encoder<W: Write + Seek> {
    wav: WavWriter<W>,
    phase: f64,
    acc: f64,
}

impl Encoder<BufWriter<File>> {
    fn new() -> Self {
        let spec = WavSpec {
            channels: 1,
            sample_rate: 44100,
            bits_per_sample: 16,
            sample_format: SampleFormat::Int,
        };
        Self {
            wav: WavWriter::create("test.wav", spec).unwrap(),
            phase: 0.0,
            acc: 0.0,
        }
    }

    fn write_header(&mut self, vis: u8) {
        self.write_tone(300.0, 1900.0);
        self.write_tone(10.0, 1200.0);
        self.write_tone(300.0, 1900.0);
        self.write_tone(30.0, 1200.0);
        for i in 0..7 {
            self.write_tone(30.0, vis_bit((vis >> i & 1) != 0));
        }
        self.write_tone(30.0, vis_bit(vis.count_ones() % 2 != 0));
        self.write_tone(30.0, 1200.0);
    }

    fn write_tone(&mut self, len_ms: f64, freq: f64) {
        let delta = freq * 2.0 * PI / self.sample_rate();

        let samples = self.sample_rate() * len_ms / 1000.0 + self.acc;
        let n = samples.floor() as usize;
        self.acc = samples - n as f64;
        for _ in 0..n {
            let sample = (self.phase.sin() * i16::MAX as f64) as i16;
            self.wav.write_sample(sample).unwrap();
            self.phase = (self.phase + delta) % (2.0 * PI);
        }
    }

    fn sample_rate(&self) -> f64 {
        self.wav.spec().sample_rate as f64
    }
}

fn to_freq(x: u8) -> f64 {
    1500.0 + (x as f64 * 3.1372549)
}

fn vis_bit(x: bool) -> f64 {
    if x { 1100.0 } else { 1300.0 }
}
