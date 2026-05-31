# 工业设备振动频谱分析平台

基于 React + Three.js + Rust + WASM 的工业设备振动频谱分析Web平台。

## 项目结构

```
tm20/
├── frontend/          # React前端应用
│   └── src/
│       ├── components/    # React组件
│       ├── wasm/          # WASM加载器
│       └── types/         # TypeScript类型
├── backend/           # Rust后端服务
│   └── src/
│       ├── mqtt/          # MQTT订阅模块
│       ├── grpc/          # gRPC服务实现
│       ├── db/            # 数据库操作
│       └── websocket/     # WebSocket推送
├── wasm-core/         # Rust WASM核心算法
│   └── src/
│       ├── fft.rs         # FFT实现
│       └── wavelet.rs     # 小波变换实现
├── proto/             # Protocol Buffers定义
├── simulator/         # 模拟传感器脚本
├── docker/            # Docker配置文件
└── docker-compose.yml # 服务编排
```

## 技术栈

### 前端
- React 18 + TypeScript
- Three.js + @react-three/fiber (3D瀑布图)
- Vite (构建工具)
- TailwindCSS (样式)

### 后端
- Rust + Actix-web
- Tonic (gRPC)
- rumqttc (MQTT客户端)
- SQLx + TimescaleDB

### WASM核心
- Rust + wasm-bindgen
- rustfft (FFT算法)

## 快速开始

### 方式一：Docker Compose (推荐)

```bash
# 1. 构建并启动所有服务
docker-compose up -d

# 2. 查看服务状态
docker-compose ps

# 3. 停止服务
docker-compose down
```

### 方式二：本地开发

#### 前置要求
- Rust 1.75+
- Node.js 20+
- wasm-pack
- Docker (用于运行Mosquitto和TimescaleDB)

#### 步骤

1. **启动基础设施服务**
```bash
docker-compose up -d mosquitto timescaledb
```

2. **构建WASM模块**
```bash
cd wasm-core
wasm-pack build --target web --out-dir ../frontend/src/wasm/pkg
```

3. **启动后端服务**
```bash
cd backend
cargo run --bin server
```

4. **启动前端服务**
```bash
cd frontend
npm install
npm run dev
```

5. **启动模拟传感器**
```bash
cd simulator
pip install -r requirements.txt
python sensor_simulator.py
```

## 访问地址

- 前端Web界面: http://localhost:3000
- 后端HTTP/WS: http://localhost:8081
- gRPC服务: localhost:50051
- MQTT Broker: localhost:1883
- TimescaleDB: localhost:5432

## 数据流

1. **模拟传感器** → MQTT Broker (振动时域数据)
2. **后端MQTT订阅** → 解析 → 存入TimescaleDB
3. **后端WebSocket** → 实时推送至前端
4. **前端WASM** → FFT计算生成频谱
5. **前端Three.js** → 3D频谱瀑布图渲染

## 核心功能

- ✅ 实时MQTT振动数据订阅
- ✅ TimescaleDB时序数据存储
- ✅ WebSocket实时数据推送
- ✅ WASM加速FFT计算
- ✅ Three.js 3D频谱瀑布图
- ✅ 交互式3D视角控制
- ✅ gRPC服务接口
- ✅ 多设备支持

## MQTT主题格式

```
sensors/{device_id}/vibration
```

消息格式:
```json
{
  "device_id": "motor-001",
  "timestamp": 1700000000000,
  "samples": [0.1, 0.2, ...],
  "sample_rate": 1000
}
```

## 开发说明

### 重新生成gRPC代码

```bash
cd backend
cargo build
```

### 重新编译WASM

```bash
cd wasm-core
wasm-pack build --target web --out-dir ../frontend/src/wasm/pkg
```

## 许可证

MIT License
