import { useState, useEffect, useRef, useCallback, useMemo } from 'react'
import type { SpectrumData } from '../types'
import { computeFFT, detectAlarms, getFrequencies, type ThresholdConfigJS } from '../wasm/wasmLoader'

const ROW_HEIGHT = 40
const VISIBLE_ROWS = 20

interface HistoryViewerProps {
  deviceId: string
  thresholds: ThresholdConfigJS[]
}

export default function HistoryViewer({ deviceId, thresholds }: HistoryViewerProps) {
  const [startTime, setStartTime] = useState<string>('')
  const [endTime, setEndTime] = useState<string>('')
  const [loading, setLoading] = useState(false)
  const [allData, setAllData] = useState<SpectrumData[]>([])
  const [scrollTop, setScrollTop] = useState(0)
  const [hasMore, setHasMore] = useState(true)
  const abortRef = useRef<AbortController | null>(null)
  const containerRef = useRef<HTMLDivElement>(null)
  const loadingRef = useRef(false)

  const formatDateTimeLocal = (timestamp: number) => {
    return new Date(timestamp).toLocaleString()
  }

  const visibleData = useMemo(() => {
    const startIdx = Math.floor(scrollTop / ROW_HEIGHT)
    const endIdx = Math.min(startIdx + VISIBLE_ROWS + 10, allData.length)
    return allData.slice(startIdx, endIdx).map((data, idx) => ({
      data,
      index: startIdx + idx,
    }))
  }, [allData, scrollTop])

  const loadMoreData = useCallback(async () => {
    if (loadingRef.current || !hasMore) return

    loadingRef.current = true
    setLoading(true)

    try {
      const start = startTime ? new Date(startTime).getTime() : Date.now() - 3600000
      const end = endTime ? new Date(endTime).getTime() : Date.now()
      const lastTimestamp = allData.length > 0 ? allData[allData.length - 1].timestamp + 1 : start

      const response = await fetch(`/api/historical?device_id=${encodeURIComponent(deviceId)}&start_time=${lastTimestamp}&end_time=${end}&page_size=100`, {
        signal: abortRef.current?.signal,
      })

      if (!response.ok) throw new Error('Failed to fetch')

      const reader = response.body?.getReader()
      const decoder = new TextDecoder()
      let buffer = ''

      while (true) {
        const { done, value } = await reader.read()
        if (done) break

        buffer += decoder.decode(value, { stream: true })
        const lines = buffer.split('\n')
        buffer = lines.pop() || ''

        for (const line of lines) {
          if (line.trim()) {
            try {
              const data = JSON.parse(line)
              const magnitudes = computeFFT(data.magnitudes, data.sample_rate)
              const alarmIndices = detectAlarms(
                magnitudes,
                getFrequencies(data.magnitudes.length * 2, data.sample_rate),
                thresholds
              )

              setAllData(prev => [...prev, { ...data, magnitudes, alarm_freq_indices: alarmIndices })
            } catch (e) {
              console.error('Parse error:', e)
            }
          }
        }
      }
    } catch (e) {
      if (e.name !== 'AbortError') {
        console.error('Load error:', e)
      }
    } finally {
      setLoading(false)
      loadingRef.current = false
    }
  }, [deviceId, startTime, endTime, allData.length, hasMore, thresholds])

  const handleScroll = useCallback((e: React.UIEvent<HTMLDivElement>) => {
    const target = e.target as HTMLDivElement
    const { scrollTop, scrollHeight, clientHeight } = target

    setScrollTop(scrollTop)

    if (scrollHeight - scrollTop - clientHeight < 200) {
      loadMoreData()
    }
  }, [loadMoreData])

  const handleSearch = useCallback(() => {
    if (abortRef.current) {
      abortRef.current.abort()
    }
    abortRef.current = new AbortController()

    setAllData([])
    setHasMore(true)
    setScrollTop(0)
    loadMoreData()
  }, [loadMoreData])

  useEffect(() => {
    return () => {
      if (abortRef.current) {
        abortRef.current.abort()
      }
    }
  }, [])

  const totalHeight = allData.length * ROW_HEIGHT

  return (
    <div className="space-y-4 h-full flex flex-col">
      <h2 className="text-lg font-semibold text-cyan-400">历史数据查询</h2>
      
      <div className="flex gap-2">
        <div className="flex-1">
          <label className="block text-xs text-gray-400 mb-1">开始时间</label>
          <input
            type="datetime-local"
            value={startTime}
            onChange={(e) => setStartTime(e.target.value)}
            className="w-full bg-gray-700 border border-gray-600 rounded px-2 py-1 text-sm text-white"
          />
        </div>
        <div className="flex-1">
          <label className="block text-xs text-gray-400 mb-1">结束时间</label>
          <input
            type="datetime-local"
            value={endTime}
            onChange={(e) => setEndTime(e.target.value)}
            className="w-full bg-gray-700 border border-gray-600 rounded px-2 py-1 text-sm text-white"
          />
        </div>
        <div className="flex items-end">
          <button
            onClick={handleSearch}
            disabled={loading}
            className="bg-cyan-600 hover:bg-cyan-700 disabled:bg-gray-500 text-white px-4 py-1 rounded text-sm"
          >
            查询
          </button>
        </div>
      </div>

      <div className="text-xs text-gray-400">
        已加载 {allData.length} 条记录
      </div>

      <div
        ref={containerRef}
        onScroll={handleScroll}
        className="flex-1 overflow-auto bg-gray-950 rounded-lg"
        style={{ position: 'relative' }}
      >
        <div style={{ height: totalHeight, position: 'relative' }}>
          {visibleData.map(({ data, index }) => (
            <div
              key={`${data.timestamp}-${index}`}
              className="border-b border-gray-800 px-4 py-2 hover:bg-gray-800/50"
              style={{
                position: 'absolute',
                top: index * ROW_HEIGHT,
                left: 0,
                right: 0,
                height: ROW_HEIGHT,
              }}
            >
              <div className="flex items-center justify-between">
                <span className="text-sm text-gray-400 font-mono text-xs">
                  {formatDateTimeLocal(data.timestamp)}
                </span>
                <span className="text-cyan-400 text-xs">
                  {data.magnitudes.length} 采样点
                </span>
                {data.alarm_freq_indices.length > 0 && (
                  <span className="bg-red-600 text-white text-xs px-2 py-0.5 rounded animate-pulse">
                  报警
                </span>
                )}
              </div>
              <div className="mt-1 h-3 bg-gray-800 rounded overflow-hidden">
                <div className="h-full flex gap-px">
                  {data.magnitudes.slice(0, 100).map((mag, i) => {
                    const height = Math.max(0, (mag + 60) / 60) * 100
                    const isAlarm = data.alarm_freq_indices.includes(i)
                    return (
                      <div
                        key={i}
                        className={`flex-1 ${isAlarm ? 'bg-red-500' : 'bg-cyan-500'}`}
                        style={{ height: `${Math.max(10, height)}%` }}
                      />
                    )
                  })}
                </div>
              </div>
            </div>
          ))}
        </div>

        {loading && (
          <div className="text-center py-4 text-gray-400 text-sm">
            加载中...
          </div>
        )}

        {!hasMore && allData.length > 0 && (
          <div className="text-center py-4 text-gray-500 text-sm">
            已加载全部数据
          </div>
          )}

        {allData.length === 0 && !loading && (
          <div className="text-center py-8 text-gray-500">
            暂无数据，请选择时间范围查询
          </div>
        )}
      </div>
    </div>
  )
}
