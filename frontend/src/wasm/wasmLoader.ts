let wasmModule: any = null
let sampleBuffer: Float32Array | null = null

export async function initWasm(): Promise<void> {
  try {
    wasmModule = await import('wasm-core')
    wasmModule.init()
    console.log('WASM module initialized successfully')
  } catch (err) {
    console.warn('Failed to load native WASM module, using fallback', err)
    wasmModule = null
  }
}

function getSampleBuffer(size: number): Float32Array {
  if (!sampleBuffer || sampleBuffer.length < size) {
    sampleBuffer = new Float32Array(size)
  }
  return sampleBuffer
}

export function computeFFT(samples: number[], sampleRate: number): number[] {
  if (wasmModule) {
    try {
      const buffer = getSampleBuffer(samples.length)
      buffer.set(samples)
      const result = wasmModule.compute_fft(buffer, sampleRate)
      return Array.from(result)
    } catch (err) {
      console.warn('WASM FFT failed, using fallback', err)
    }
  }
  return computeFFTFallback(samples, sampleRate)
}

export interface ThresholdConfigJS {
  freqMin: number
  freqMax: number
  thresholdDb: number
}

export function detectAlarms(
  magnitudes: number[],
  frequencies: number[],
  thresholds: ThresholdConfigJS[]
): number[] {
  if (wasmModule) {
    try {
      const magBuffer = new Float32Array(magnitudes)
      const freqBuffer = new Float32Array(frequencies)
      const wasmThresholds = thresholds.map(
        t => new wasmModule.ThresholdConfig(t.freqMin, t.freqMax, t.thresholdDb)
      )
      const result = wasmModule.detect_alarms(magBuffer, freqBuffer, wasmThresholds)
      return Array.from(result)
    } catch (err) {
      console.warn('WASM detect_alarms failed, using fallback', err)
    }
  }
  return detectAlarmsFallback(magnitudes, frequencies, thresholds)
}

function detectAlarmsFallback(
  magnitudes: number[],
  frequencies: number[],
  thresholds: ThresholdConfigJS[]
): number[] {
  const alarmIndices: number[] = []

  for (const threshold of thresholds) {
    for (let i = 0; i < frequencies.length; i++) {
      const freq = frequencies[i]
      if (freq >= threshold.freqMin && freq <= threshold.freqMax) {
        if (magnitudes[i] > threshold.thresholdDb) {
          alarmIndices.push(i)
        }
      }
    }
  }

  return [...new Set(alarmIndices)].sort((a, b) => a - b)
}

export function getFrequencies(sampleCount: number, sampleRate: number): number[] {
  if (wasmModule) {
    try {
      return wasmModule.get_frequencies(sampleCount, sampleRate)
    } catch (err) {
      console.warn('WASM get_frequencies failed, using fallback', err)
    }
  }
  return getFrequenciesFallback(sampleCount, sampleRate)
}

const windowCache = new Float32Array(4096)
let windowCacheSize = 0

function getHanningWindow(n: number): Float32Array {
  if (windowCacheSize !== n) {
    for (let i = 0; i < n; i++) {
      const t = i / (n - 1)
      windowCache[i] = 0.5 * (1 - Math.cos(2 * Math.PI * t))
    }
    windowCacheSize = n
  }
  return windowCache.subarray(0, n)
}

function computeFFTFallback(samples: number[], sampleRate: number): number[] {
  const n = samples.length
  const n2 = Math.floor(n / 2)
  const magnitudes: number[] = new Array(n2)

  const window = getHanningWindow(n)
  
  for (let k = 0; k < n2; k++) {
    let real = 0
    let imag = 0
    for (let t = 0; t < n; t++) {
      const windowed = samples[t] * window[t]
      const angle = (-2 * Math.PI * k * t) / n
      real += windowed * Math.cos(angle)
      imag += windowed * Math.sin(angle)
    }
    const magnitude = Math.sqrt(real * real + imag * imag) / (n * 0.5)
    const db = 20 * Math.log10(Math.max(magnitude, 1e-10))
    magnitudes[k] = db
  }

  return magnitudes
}

function getFrequenciesFallback(sampleCount: number, sampleRate: number): number[] {
  const n2 = Math.floor(sampleCount / 2)
  const freqResolution = sampleRate / sampleCount
  const frequencies: number[] = new Array(n2)

  for (let i = 0; i < n2; i++) {
    frequencies[i] = i * freqResolution
  }

  return frequencies
}
