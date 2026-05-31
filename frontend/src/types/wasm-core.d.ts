declare module 'wasm-core' {
  export function init(): void
  export function compute_fft(samples: Float32Array, sampleRate: number): Float32Array
  export function compute_fft_with_freqs(samples: Float32Array, sampleRate: number): Float32Array
  export function get_frequencies(sampleCount: number, sampleRate: number): Float32Array
  export function compute_wavelet(samples: Float32Array, sampleRate: number, scales: number): Float32Array

  export class ThresholdConfig {
    constructor(freqMin: number, freqMax: number, thresholdDb: number)
  }

  export interface AlarmResult {
    triggered: boolean
    max_magnitude: number
    freq_indices: Uint32Array
  }

  export function detect_alarms(
    magnitudes: Float32Array,
    frequencies: Float32Array,
    thresholds: ThresholdConfig[]
  ): Uint32Array

  export function detect_alarms_with_details(
    magnitudes: Float32Array,
    frequencies: Float32Array,
    thresholds: ThresholdConfig[]
  ): AlarmResult[]
}
