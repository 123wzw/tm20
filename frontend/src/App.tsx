import { useState, useEffect, useRef, useCallback } from 'react'
import SpectrumCanvas from './components/SpectrumCanvas'
import ControlPanel from './components/ControlPanel'
import StatusBar from './components/StatusBar'
import ThresholdManager from './components/ThresholdManager'
import { initWasm, computeFFT, detectAlarms, getFrequencies, type ThresholdConfigJS } from './wasm/wasmLoader'
import { getThresholds } from './api/thresholdApi'
import type { VibrationData, AlarmThreshold, ThresholdUpdateMessage } from './types'

class CircularBuffer<T> {
  private buffer: T[]
  private maxSize: number
  private start: number
  private length: number

  constructor(maxSize: number) {
    this.buffer = new Array(maxSize)
    this.maxSize = maxSize
    this.start = 0
    this.length = 0
  }

  push(item: T): void {
    const index = (this.start + this.length) % this.maxSize
    this.buffer[index] = item
    if (this.length < this.maxSize) {
      this.length++
    } else {
      this.start = (this.start + 1) % this.maxSize
    }
  }

  toArray(): T[] {
    const result: T[] = []
    for (let i = 0; i < this.length; i++) {
      result.push(this.buffer[(this.start + i) % this.maxSize])
    }
    return result
  }

  clear(): void {
    this.buffer = new Array(this.maxSize)
    this.start = 0
    this.length = 0
  }

  getLength(): number {
    return this.length
  }
}

type ThresholdConfigWithId = ThresholdConfigJS & { id: string }

function App() {
  const [isWasmReady, setIsWasmReady] = useState(false)
  const [isConnected, setIsConnected] = useState(false)
  const [spectra, setSpectra] = useState<number[][]>([])
  const [alarmIndicesPerFrame, setAlarmIndicesPerFrame] = useState<Set<number>[]>([])
  const [thresholds, setThresholds] = useState<AlarmThreshold[]>([])
  const [deviceId, setDeviceId] = useState('motor-001')
  const [frameCount, setFrameCount] = useState(0)
  const [activeTab, setActiveTab] = useState<'control' | 'thresholds' | 'history'>('control')
  const wsRef = useRef<WebSocket | null>(null)
  const spectraBufferRef = useRef<CircularBuffer<number[]>>(new CircularBuffer(100))
  const alarmBufferRef = useRef<CircularBuffer<Set<number>>>(new CircularBuffer(100))
  const thresholdsRef = useRef<ThresholdConfigWithId[]>([])
  const frequenciesRef = useRef<number[]>([])
  const maxFrames = 100

  useEffect(() => {
    initWasm()
      .then(() => setIsWasmReady(true))
      .catch(err => console.error('WASM init failed:', err))
  }, [])

  useEffect(() => {
    getThresholds()
      .then(setThresholds)
      .catch(err => console.error('Failed to load thresholds:', err))
  }, [])

  useEffect(() => {
    if (!isWasmReady) return
    frequenciesRef.current = getFrequencies(1024, 1000)
  }, [isWasmReady])

  useEffect(() => {
    const activeThresholds = thresholds
      .filter(t => t.enabled && t.device_id === deviceId)
      .map(t => ({
        id: t.id,
        freqMin: t.freq_min,
        freqMax: t.freq_max,
        thresholdDb: t.threshold_db,
      }))
    thresholdsRef.current = activeThresholds
  }, [thresholds, deviceId])

  const handleVibrationData = useCallback((data: VibrationData) => {
    if (!isWasmReady) return

    try {
      const magnitudes = computeFFT(data.samples, data.sample_rate)
      const alarmIndices = detectAlarms(
        magnitudes,
        frequenciesRef.current,
        thresholdsRef.current
      )
      const alarmSet = new Set(alarmIndices)

      spectraBufferRef.current.push(magnitudes)
      alarmBufferRef.current.push(alarmSet)

      setSpectra(spectraBufferRef.current.toArray())
      setAlarmIndicesPerFrame(alarmBufferRef.current.toArray())
      setFrameCount(prev => prev + 1)
    } catch (err) {
      console.error('FFT computation failed:', err)
    }
  }, [isWasmReady])

  const handleThresholdUpdate = useCallback((message: ThresholdUpdateMessage) => {
    if (message.type === 'update') {
      setThresholds(prev => {
        const existing = prev.find(t => t.id === message.threshold.id)
        if (existing) {
          return prev.map(t => t.id === message.threshold.id 
            ? { ...message.threshold, created_at: existing.created_at }
            : t
          )
        } else if (message.threshold.enabled) {
          return [...prev, { 
            ...message.threshold, 
            created_at: message.threshold.updated_at 
          }]
        } else {
          return prev.filter(t => t.id !== message.threshold.id)
        }
      })
    }
  }, [])

  useEffect(() => {
    if (!isWasmReady) return

    const protocol = window.location.protocol === 'https:' ? 'wss:' : 'ws:'
    const wsUrl = `${protocol}//localhost:8081/ws`
    
    const ws = new WebSocket(wsUrl)
    wsRef.current = ws

    ws.onopen = () => setIsConnected(true)
    ws.onclose = () => setIsConnected(false)
    ws.onerror = () => setIsConnected(false)
    
    ws.onmessage = (event) => {
      try {
        const data = JSON.parse(event.data)
        
        if (data.threshold) {
          handleThresholdUpdate(data as ThresholdUpdateMessage)
        } else if (data.device_id) {
          if (data.device_id === deviceId) {
            handleVibrationData(data as VibrationData)
          }
        }
      } catch (err) {
        console.error('Failed to parse message:', err)
      }
    }

    return () => {
      ws.close()
    }
  }, [isWasmReady, deviceId, handleVibrationData, handleThresholdUpdate])

  const clearSpectra = () => {
    spectraBufferRef.current.clear()
    alarmBufferRef.current.clear()
    setSpectra([])
    setAlarmIndicesPerFrame([])
    setFrameCount(0)
  }

  const handleThresholdsChange = (newThresholds: AlarmThreshold[]) => {
    setThresholds(newThresholds)
  }

  return (
    <div className="min-h-screen bg-gray-900 text-white">
      <header className="bg-gray-800 border-b border-gray-700 px-6 py-4">
        <div className="flex items-center justify-between">
          <div>
            <h1 className="text-2xl font-bold text-cyan-400">
              工业设备振动频谱分析平台
            </h1>
            <p className="text-gray-400 text-sm mt-1">
              Vibration Spectrum Analysis Platform
            </p>
          </div>
          <div className="flex gap-2">
            <button
              onClick={() => setActiveTab('control')}
              className={`px-4 py-2 rounded text-sm font-medium transition-colors ${
                activeTab === 'control'
                  ? 'bg-cyan-600 text-white'
                  : 'bg-gray-700 text-gray-300 hover:bg-gray-600'
              }`}
            >
              实时监控
            </button>
            <button
              onClick={() => setActiveTab('thresholds')}
              className={`px-4 py-2 rounded text-sm font-medium transition-colors ${
                activeTab === 'thresholds'
                  ? 'bg-cyan-600 text-white'
                  : 'bg-gray-700 text-gray-300 hover:bg-gray-600'
              }`}
            >
              报警阈值
            </button>
            <button
              onClick={() => setActiveTab('history')}
              className={`px-4 py-2 rounded text-sm font-medium transition-colors ${
                activeTab === 'history'
                  ? 'bg-cyan-600 text-white'
                  : 'bg-gray-700 text-gray-300 hover:bg-gray-600'
              }`}
            >
              历史数据
            </button>
          </div>
        </div>
      </header>

      <div className="flex h-[calc(100vh-80px)]">
        <aside className="w-80 bg-gray-800 border-r border-gray-700 p-4 overflow-y-auto">
          {activeTab === 'control' && (
            <ControlPanel
              deviceId={deviceId}
              onDeviceChange={setDeviceId}
              onClear={clearSpectra}
              frameCount={frameCount}
            />
          )}
          {activeTab === 'thresholds' && (
            <ThresholdManager
              thresholds={thresholds}
              onThresholdChange={handleThresholdsChange}
            />
          )}
          {activeTab === 'history' && (
            <HistoryViewer
              deviceId={deviceId}
              thresholds={thresholds.filter(t => t.enabled && t.device_id === deviceId).map(t => ({
                freqMin: t.freq_min,
                freqMax: t.freq_max,
                thresholdDb: t.threshold_db,
              }))}
            />
          )}
        </aside>

        <main className="flex-1 flex flex-col">
          <div className="flex-1 p-4">
            <SpectrumCanvas
              spectra={spectra}
              maxFrames={maxFrames}
              alarmIndicesPerFrame={alarmIndicesPerFrame}
            />
          </div>
          
          <StatusBar
            isConnected={isConnected}
            isWasmReady={isWasmReady}
            deviceId={deviceId}
            frameCount={frameCount}
          />
        </main>
      </div>
    </div>
  )
}

export default App
