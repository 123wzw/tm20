use rustfft::{FftPlanner, num_complex::Complex};

pub struct FftResult {
    pub frequencies: Vec<f32>,
    pub magnitudes: Vec<f32>,
}

pub fn compute_fft(samples: &[f32], sample_rate: f32) -> Result<FftResult, String> {
    if samples.len() < 2 {
        return Err("Sample count too small".to_string());
    }

    let n = samples.len();
    
    let windowed: Vec<f32> = samples.iter()
        .enumerate()
        .map(|(i, &x)| x * hanning(i, n))
        .collect();

    let mut complex_samples: Vec<Complex<f32>> = windowed
        .iter()
        .map(|&x| Complex::new(x, 0.0))
        .collect();

    let mut planner = FftPlanner::<f32>::new();
    let fft = planner.plan_fft_forward(n);
    fft.process(&mut complex_samples);

    let magnitudes: Vec<f32> = complex_samples
        .iter()
        .take(n / 2)
        .map(|c| c.norm() / (n as f32 * 0.5))
        .map(|m| 20.0 * m.log10().max(-100.0))
        .collect();

    let frequencies = get_frequency_bins(n, sample_rate);

    Ok(FftResult {
        frequencies,
        magnitudes,
    })
}

pub fn get_frequency_bins(sample_count: usize, sample_rate: f32) -> Vec<f32> {
    let n = sample_count;
    let bin_count = n / 2;
    let freq_resolution = sample_rate / n as f32;

    (0..bin_count)
        .map(|i| i as f32 * freq_resolution)
        .collect()
}

fn hanning(i: usize, n: usize) -> f32 {
    let t = i as f32 / (n - 1) as f32;
    0.5 * (1.0 - (2.0 * std::f32::consts::PI * t).cos())
}
