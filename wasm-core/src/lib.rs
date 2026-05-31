mod fft;
mod wavelet;

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct ThresholdConfig {
    freq_min: f32,
    freq_max: f32,
    threshold_db: f32,
}

#[wasm_bindgen]
impl ThresholdConfig {
    #[wasm_bindgen(constructor)]
    pub fn new(freq_min: f32, freq_max: f32, threshold_db: f32) -> Self {
        Self {
            freq_min,
            freq_max,
            threshold_db,
        }
    }
}

#[wasm_bindgen]
pub struct AlarmResult {
    pub triggered: bool,
    pub max_magnitude: f32,
    freq_indices: Vec<u32>,
}

#[wasm_bindgen]
impl AlarmResult {
    #[wasm_bindgen(getter)]
    pub fn freq_indices(&self) -> Vec<u32> {
        self.freq_indices.clone()
    }
}

#[wasm_bindgen]
pub fn compute_fft(samples: &[f32], sample_rate: f32) -> Result<Vec<f32>, JsValue> {
    let result = fft::compute_fft(samples, sample_rate)
        .map_err(|e| JsValue::from_str(&e))?;
    Ok(result.magnitudes)
}

#[wasm_bindgen]
pub fn compute_fft_with_freqs(samples: &[f32], sample_rate: f32) -> Result<Vec<f32>, JsValue> {
    let result = fft::compute_fft(samples, sample_rate)
        .map_err(|e| JsValue::from_str(&e))?;
    
    let mut combined = Vec::with_capacity(result.frequencies.len() * 2);
    for i in 0..result.frequencies.len() {
        combined.push(result.frequencies[i]);
        combined.push(result.magnitudes[i]);
    }
    Ok(combined)
}

#[wasm_bindgen]
pub fn get_frequencies(sample_count: usize, sample_rate: f32) -> Vec<f32> {
    fft::get_frequency_bins(sample_count, sample_rate)
}

#[wasm_bindgen]
pub fn compute_wavelet(samples: &[f32], sample_rate: f32, scales: usize) -> Result<Vec<f32>, JsValue> {
    let result = wavelet::compute_cwt(samples, sample_rate, scales)
        .map_err(|e| JsValue::from_str(&e))?;
    Ok(result)
}

#[wasm_bindgen]
pub fn detect_alarms(
    magnitudes: &[f32],
    frequencies: &[f32],
    thresholds: &[ThresholdConfig],
) -> Result<Vec<u32>, JsValue> {
    if magnitudes.len() != frequencies.len() {
        return Err(JsValue::from_str("Magnitudes and frequencies length mismatch"));
    }

    let mut alarm_indices = Vec::new();

    for threshold in thresholds {
        for (i, &freq) in frequencies.iter().enumerate() {
            if freq >= threshold.freq_min && freq <= threshold.freq_max {
                if magnitudes[i] > threshold.threshold_db {
                    alarm_indices.push(i as u32);
                }
            }
        }
    }

    alarm_indices.sort();
    alarm_indices.dedup();

    Ok(alarm_indices)
}

#[wasm_bindgen]
pub fn detect_alarms_with_details(
    magnitudes: &[f32],
    frequencies: &[f32],
    thresholds: &[ThresholdConfig],
) -> Result<js_sys::Array, JsValue> {
    if magnitudes.len() != frequencies.len() {
        return Err(JsValue::from_str("Magnitudes and frequencies length mismatch"));
    }

    let results = js_sys::Array::new();

    for threshold in thresholds {
        let mut triggered = false;
        let mut max_mag = f32::NEG_INFINITY;
        let mut indices = Vec::new();

        for (i, &freq) in frequencies.iter().enumerate() {
            if freq >= threshold.freq_min && freq <= threshold.freq_max {
                if magnitudes[i] > max_mag {
                    max_mag = magnitudes[i];
                }
                if magnitudes[i] > threshold.threshold_db {
                    triggered = true;
                    indices.push(i as u32);
                }
            }
        }

        let result = AlarmResult {
            triggered,
            max_magnitude: max_mag,
            freq_indices: indices,
        };

        results.push(&JsValue::from(result));
    }

    Ok(results)
}

#[wasm_bindgen(start)]
pub fn init() {
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();
}
