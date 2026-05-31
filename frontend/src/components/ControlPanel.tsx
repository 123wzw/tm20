interface ControlPanelProps {
  deviceId: string
  onDeviceChange: (id: string) => void
  onClear: () => void
  frameCount: number
}

export default function ControlPanel({
  deviceId,
  onDeviceChange,
  onClear,
  frameCount,
}: ControlPanelProps) {
  const devices = ['motor-001', 'motor-002', 'pump-001', 'fan-001']

  return (
    <div className="space-y-6">
      <div>
        <h2 className="text-lg font-semibold text-cyan-400 mb-4">控制面板</h2>
      </div>

      <div className="space-y-4">
        <div>
          <label className="block text-sm font-medium text-gray-300 mb-2">
            设备选择
          </label>
          <select
            value={deviceId}
            onChange={(e) => onDeviceChange(e.target.value)}
            className="w-full bg-gray-700 border border-gray-600 rounded-md px-3 py-2 text-white focus:outline-none focus:ring-2 focus:ring-cyan-500"
          >
            {devices.map((device) => (
              <option key={device} value={device}>
                {device}
              </option>
            ))}
          </select>
        </div>

        <div>
          <label className="block text-sm font-medium text-gray-300 mb-2">
            已接收帧数
          </label>
          <div className="bg-gray-700 rounded-md px-3 py-2 text-right font-mono text-xl text-cyan-400">
            {frameCount}
          </div>
        </div>

        <button
          onClick={onClear}
          className="w-full bg-red-600 hover:bg-red-700 text-white font-medium py-2 px-4 rounded-md transition-colors"
        >
          清空数据
        </button>
      </div>

      <div className="border-t border-gray-700 pt-4">
        <h3 className="text-sm font-semibold text-gray-400 mb-3">图例说明</h3>
        <div className="space-y-2 text-xs">
          <div className="flex items-center gap-2">
            <div className="w-4 h-4 bg-red-500 rounded"></div>
            <span className="text-gray-400">高幅值 (0 dB)</span>
          </div>
          <div className="flex items-center gap-2">
            <div className="w-4 h-4 bg-yellow-500 rounded"></div>
            <span className="text-gray-400">中幅值 (-40 dB)</span>
          </div>
          <div className="flex items-center gap-2">
            <div className="w-4 h-4 bg-blue-500 rounded"></div>
            <span className="text-gray-400">低幅值 (-80 dB)</span>
          </div>
        </div>
      </div>

      <div className="border-t border-gray-700 pt-4">
        <h3 className="text-sm font-semibold text-gray-400 mb-3">坐标轴说明</h3>
        <div className="space-y-2 text-xs text-gray-400">
          <p><span className="text-red-400">X轴</span>: 频率 (Hz)</p>
          <p><span className="text-green-400">Y轴</span>: 幅值 (dB)</p>
          <p><span className="text-blue-400">Z轴</span>: 时间 (帧)</p>
        </div>
      </div>

      <div className="border-t border-gray-700 pt-4">
        <h3 className="text-sm font-semibold text-gray-400 mb-3">操作提示</h3>
        <div className="space-y-1 text-xs text-gray-500">
          <p>• 鼠标左键拖动: 旋转视角</p>
          <p>• 鼠标右键拖动: 平移视角</p>
          <p>• 滚轮: 缩放</p>
        </div>
      </div>
    </div>
  )
}
