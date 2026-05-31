export interface VibrationData {
  device_id: string
  timestamp: number
  samples: number[]
  sample_rate: number
}

export interface SpectrumData {
  device_id: string
  timestamp: number
  frequencies: number[]
  magnitudes: number[]
  sample_rate: number
  alarm_freq_indices: number[]
}

export interface SpectrumFrame {
  magnitudes: number[]
  timestamp: number
  alarmIndices: Set<number>
}

export interface AlarmThreshold {
  id: string
  device_id: string
  name: string
  freq_min: number
  freq_max: number
  threshold_db: number
  consecutive_hits: number
  enabled: boolean
  created_at: number
  updated_at: number
}

export interface ThresholdUpdateMessage {
  type: string
  threshold: Omit<AlarmThreshold, 'created_at'>
}
