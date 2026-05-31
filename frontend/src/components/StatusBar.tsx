interface StatusBarProps {
  isConnected: boolean
  isWasmReady: boolean
  deviceId: string
  frameCount: number
}

export default function StatusBar({
  isConnected,
  isWasmReady,
  deviceId,
  frameCount,
}: StatusBarProps) {
  return (
    <div className="bg-gray-800 border-t border-gray-700 px-6 py-3">
      <div className="flex items-center justify-between">
        <div className="flex items-center gap-6">
          <div className="flex items-center gap-2">
            <div
              className={`w-3 h-3 rounded-full ${
                isConnected ? 'bg-green-500' : 'bg-red-500'
              } animate-pulse`}
            ></div>
            <span className="text-sm text-gray-300">
              WebSocket: {isConnected ? '已连接' : '未连接'}
            </span>
          </div>

          <div className="flex items-center gap-2">
            <div
              className={`w-3 h-3 rounded-full ${
                isWasmReady ? 'bg-green-500' : 'bg-yellow-500'
              }`}
            ></div>
            <span className="text-sm text-gray-300">
              WASM: {isWasmReady ? '已就绪' : '加载中...'}
            </span>
          </div>
        </div>

        <div className="flex items-center gap-6">
          <div className="text-sm text-gray-300">
            设备: <span className="text-cyan-400 font-mono">{deviceId}</span>
          </div>
          <div className="text-sm text-gray-300">
            总帧数: <span className="text-cyan-400 font-mono">{frameCount}</span>
          </div>
        </div>
      </div>
    </div>
  )
}
