import { useState, useEffect } from 'react'
import type { AlarmThreshold } from '../types'
import { getThresholds, updateThreshold, deleteThreshold } from '../api/thresholdApi'

interface ThresholdManagerProps {
  thresholds: AlarmThreshold[]
  onThresholdChange: (thresholds: AlarmThreshold[]) => void
}

const defaultThreshold: Partial<AlarmThreshold> = {
  device_id: 'motor-001',
  name: '',
  freq_min: 0,
  freq_max: 500,
  threshold_db: -20,
  consecutive_hits: 3,
  enabled: true,
}

export default function ThresholdManager({
  thresholds,
  onThresholdChange,
}: ThresholdManagerProps) {
  const [showForm, setShowForm] = useState(false)
  const [editingId, setEditingId] = useState<string | null>(null)
  const [formData, setFormData] = useState<Partial<AlarmThreshold>>(defaultThreshold)
  const [loading, setLoading] = useState(false)

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault()
    setLoading(true)

    try {
      const data = editingId ? { ...formData, id: editingId } : formData
      const saved = await updateThreshold(data)

      if (editingId) {
        onThresholdChange(
          thresholds.map(t => (t.id === editingId ? saved : t))
        )
      } else {
        onThresholdChange([...thresholds, saved])
      }

      setShowForm(false)
      setEditingId(null)
      setFormData(defaultThreshold)
    } catch (err) {
      console.error('Failed to save threshold:', err)
    } finally {
      setLoading(false)
    }
  }

  const handleEdit = (threshold: AlarmThreshold) => {
    setFormData(threshold)
    setEditingId(threshold.id)
    setShowForm(true)
  }

  const handleDelete = async (id: string) => {
    if (!confirm('确定要删除这个报警阈值吗？')) return

    try {
      await deleteThreshold(id)
      onThresholdChange(thresholds.filter(t => t.id !== id))
    } catch (err) {
      console.error('Failed to delete threshold:', err)
    }
  }

  const handleToggleEnabled = async (threshold: AlarmThreshold) => {
    try {
      const updated = await updateThreshold({
        ...threshold,
        enabled: !threshold.enabled,
      })
      onThresholdChange(
        thresholds.map(t => (t.id === threshold.id ? updated : t))
      )
    } catch (err) {
      console.error('Failed to toggle threshold:', err)
    }
  }

  return (
    <div className="space-y-4">
      <div className="flex items-center justify-between">
        <h2 className="text-lg font-semibold text-cyan-400">报警阈值管理</h2>
        <button
          onClick={() => {
            setFormData(defaultThreshold)
            setEditingId(null)
            setShowForm(true)
          }}
          className="bg-cyan-600 hover:bg-cyan-700 text-white text-sm px-3 py-1 rounded transition-colors"
        >
          + 添加阈值
        </button>
      </div>

      {showForm && (
        <form
          onSubmit={handleSubmit}
          className="bg-gray-700 p-4 rounded-md space-y-3"
        >
          <h3 className="font-medium text-white mb-2">
            {editingId ? '编辑阈值' : '添加阈值'}
          </h3>

          <div className="grid grid-cols-2 gap-3">
            <div>
              <label className="block text-xs text-gray-400 mb-1">设备ID</label>
              <input
                type="text"
                value={formData.device_id}
                onChange={(e) =>
                  setFormData({ ...formData, device_id: e.target.value })
                }
                className="w-full bg-gray-600 border border-gray-500 rounded px-2 py-1 text-sm text-white focus:outline-none focus:ring-1 focus:ring-cyan-500"
                required
              />
            </div>
            <div>
              <label className="block text-xs text-gray-400 mb-1">规则名称</label>
              <input
                type="text"
                value={formData.name}
                onChange={(e) =>
                  setFormData({ ...formData, name: e.target.value })
                }
                className="w-full bg-gray-600 border border-gray-500 rounded px-2 py-1 text-sm text-white focus:outline-none focus:ring-1 focus:ring-cyan-500"
                required
              />
            </div>
          </div>

          <div className="grid grid-cols-2 gap-3">
            <div>
              <label className="block text-xs text-gray-400 mb-1">最小频率 (Hz)</label>
              <input
                type="number"
                value={formData.freq_min}
                onChange={(e) =>
                  setFormData({
                    ...formData,
                    freq_min: parseFloat(e.target.value) || 0,
                  })
                }
                className="w-full bg-gray-600 border border-gray-500 rounded px-2 py-1 text-sm text-white focus:outline-none focus:ring-1 focus:ring-cyan-500"
                required
              />
            </div>
            <div>
              <label className="block text-xs text-gray-400 mb-1">最大频率 (Hz)</label>
              <input
                type="number"
                value={formData.freq_max}
                onChange={(e) =>
                  setFormData({
                    ...formData,
                    freq_max: parseFloat(e.target.value) || 0,
                  })
                }
                className="w-full bg-gray-600 border border-gray-500 rounded px-2 py-1 text-sm text-white focus:outline-none focus:ring-1 focus:ring-cyan-500"
                required
              />
            </div>
          </div>

          <div className="grid grid-cols-2 gap-3">
            <div>
              <label className="block text-xs text-gray-400 mb-1">阈值 (dB)</label>
              <input
                type="number"
                step="0.1"
                value={formData.threshold_db}
                onChange={(e) =>
                  setFormData({
                    ...formData,
                    threshold_db: parseFloat(e.target.value) || 0,
                  })
                }
                className="w-full bg-gray-600 border border-gray-500 rounded px-2 py-1 text-sm text-white focus:outline-none focus:ring-1 focus:ring-cyan-500"
                required
              />
            </div>
            <div>
              <label className="block text-xs text-gray-400 mb-1">连续触发次数</label>
              <input
                type="number"
                min="1"
                value={formData.consecutive_hits}
                onChange={(e) =>
                  setFormData({
                    ...formData,
                    consecutive_hits: parseInt(e.target.value) || 1,
                  })
                }
                className="w-full bg-gray-600 border border-gray-500 rounded px-2 py-1 text-sm text-white focus:outline-none focus:ring-1 focus:ring-cyan-500"
                required
              />
            </div>
          </div>

          <div className="flex gap-2 pt-2">
            <button
              type="submit"
              disabled={loading}
              className="flex-1 bg-cyan-600 hover:bg-cyan-700 disabled:bg-gray-500 text-white py-2 rounded transition-colors"
            >
              {loading ? '保存中...' : editingId ? '更新' : '创建'}
            </button>
            <button
              type="button"
              onClick={() => {
                setShowForm(false)
                setEditingId(null)
              }}
              className="flex-1 bg-gray-600 hover:bg-gray-500 text-white py-2 rounded transition-colors"
            >
              取消
            </button>
          </div>
        </form>
      )}

      <div className="space-y-2 max-h-96 overflow-y-auto">
        {thresholds.length === 0 ? (
          <p className="text-gray-500 text-sm text-center py-4">
            暂无报警阈值配置
          </p>
        ) : (
          thresholds.map((threshold) => (
            <div
              key={threshold.id}
              className={`p-3 rounded-md border ${
                threshold.enabled
                  ? 'bg-gray-700 border-gray-600'
                  : 'bg-gray-800 border-gray-700 opacity-60'
              }`}
            >
              <div className="flex items-start justify-between mb-2">
                <div>
                  <h4 className="font-medium text-white">{threshold.name}</h4>
                  <p className="text-xs text-gray-400">{threshold.device_id}</p>
                </div>
                <div className="flex gap-1">
                  <button
                    onClick={() => handleToggleEnabled(threshold)}
                    className={`px-2 py-1 text-xs rounded ${
                      threshold.enabled
                        ? 'bg-green-600 hover:bg-green-700'
                        : 'bg-gray-600 hover:bg-gray-500'
                    } text-white`}
                  >
                    {threshold.enabled ? '启用' : '禁用'}
                  </button>
                  <button
                    onClick={() => handleEdit(threshold)}
                    className="px-2 py-1 text-xs bg-blue-600 hover:bg-blue-700 text-white rounded"
                  >
                    编辑
                  </button>
                  <button
                    onClick={() => handleDelete(threshold.id)}
                    className="px-2 py-1 text-xs bg-red-600 hover:bg-red-700 text-white rounded"
                  >
                    删除
                  </button>
                </div>
              </div>
              <div className="grid grid-cols-3 gap-2 text-xs">
                <div className="bg-gray-800 p-2 rounded">
                  <span className="text-gray-400">频率范围</span>
                  <p className="text-cyan-400 font-mono">
                    {threshold.freq_min} - {threshold.freq_max} Hz
                  </p>
                </div>
                <div className="bg-gray-800 p-2 rounded">
                  <span className="text-gray-400">阈值</span>
                  <p className="text-yellow-400 font-mono">{threshold.threshold_db} dB</p>
                </div>
                <div className="bg-gray-800 p-2 rounded">
                  <span className="text-gray-400">连续触发</span>
                  <p className="text-purple-400 font-mono">{threshold.consecutive_hits} 次</p>
                </div>
              </div>
            </div>
          ))
        )}
      </div>
    </div>
  )
}
