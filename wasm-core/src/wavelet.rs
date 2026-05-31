use std::f32::consts::PI;

pub fn compute_cwt(samples: &[f32], sample_rate: f32, num_scales: usize) -> Result<Vec<f32>, String> {
    let n = samples.len();
    if n < 2 {
        return Err("Sample count too small".to_string());
    }

    let dt = 1.0 / sample_rate;
    let min_scale = 1.0;
    let max_scale = (n / 4) as f32;
    let scales = logspace(min_scale, max_scale, num_scales);

    let mut result = Vec::with_capacity(num_scales * n);

    for &scale in &scales {
        let wavelet = morlet_wavelet(scale, dt, n);
        let conv = convolve(samples, &wavelet);
        
        for &c in &conv {
            result.push(c.norm());
        }
    }

    Ok(result)
}

fn logspace(start: f32, end: f32, n: usize) -> Vec<f32> {
    let log_start = start.ln();
    let log_end = end.ln();
    let step = (log_end - log_start) / (n - 1) as f32;
    
    (0..n)
        .map(|i| (log_start + step * i as f32).exp())
        .collect()
}

fn morlet_wavelet(scale: f32, dt: f32, n: usize) -> Vec<num_complex::Complex<f32>> {
    use num_complex::Complex;
    
    let omega0 = 5.0;
    let sigma = omega0;
    let mut result = Vec::with_capacity(n);
    
    for i in 0..n {
        let t = (i as f32 - n as f32 / 2.0) * dt;
        let t_scaled = t / scale;
        
        let envelope = (-0.5 * t_scaled * t_scaled).exp();
        let carrier = Complex::new(0.0, omega0 * t_scaled).exp();
        let normalization = 1.0 / (scale.sqrt() * PI.powf(0.25));
        
        result.push(normalization * envelope * carrier);
    }
    
    result
}

fn convolve(a: &[f32], b: &[num_complex::Complex<f32>]) -> Vec<num_complex::Complex<f32>> {
    use num_complex::Complex;
    
    let n = a.len();
    let mut result = vec![Complex::new(0.0, 0.0); n];
    
    for i in 0..n {
        let mut sum = Complex::new(0.0, 0.0);
        for j in 0..n {
            let k = (i + j) % n;
            sum += a[j] * b[k];
        }
        result[i] = sum;
    }
    
    result
}
