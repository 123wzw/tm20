# 工业设备振动频谱分析平台 - 技术架构文档

## 1. 技术栈选型

### 1.1 前端技术栈
- **框架**：React 18 + TypeScript
- **3D渲染**：Three.js + @react-three/fiber
- **API通信**：gRPC-Web + Envoy代理
- **构建工具**：Vite
- **样式方案**：TailwindCSS

### 1.2 后端技术栈
- **语言**：Rust (stable)
- **Web框架**：Actix-web
- **gRPC框架**：Tonic
- **MQTT客户端**：rumqttc
- **数据库**：TimescaleDB (PostgreSQL扩展)
- **ORM**：SQLx

### 1.3 WASM核心库
- **语言**：Rust
- **工具链**：wasm-pack
- **FFT库**：rustfft
- **绑定生成**：wasm-bindgen

### 1.4 基础设施
- **MQTT Broker**：Eclipse Mosquitto
- **数据库**：TimescaleDB
- **gRPC代理**：Envoy
- **容器化**：Docker Compose

## 2. 项目目录结构

```
tm20/
├── frontend/              # React前端应用
│   ├── src/
│   │   ├── components/    # React组件
│   │   ├── grpc/          # gRPC客户端代码
│   │   ├── wasm/          # WASM模块加载
│   │   └── three/         # Three.js场景
│   └── package.json
├── backend/               # Rust后端服务
│   ├── src/
│   │   ├── mqtt/          # MQTT订阅模块
│   │   ├── grpc/          # gRPC服务实现
│   │   ├── db/            # 数据库操作
│   │   └── websocket/     # WebSocket推送
│   └── Cargo.toml
├── wasm-core/             # Rust WASM核心算法
│   ├── src/
│   │   ├── fft.rs         # FFT实现
│   │   └── wavelet.rs     # 小波变换实现
│   └── Cargo.toml
├── proto/                 # Protocol Buffers定义
│   └── spectrum.proto     # 频谱数据结构和服务
└── docker-compose.yml     # 服务编排
```

## 3. 核心数据结构

### 3.1 Proto定义 (spectrum.proto)

```protobuf
syntax = "proto3";

package spectrum;

// 振动时域数据
message VibrationData {
    string device_id = 1;
    int64 timestamp = 2;
    repeated float samples = 3;
    float sample_rate = 4;
}

// 频谱数据
message SpectrumData {
    string device_id = 1;
    int64 timestamp = 2;
    repeated float frequencies = 3;
    repeated float magnitudes = 4;
    float sample_rate = 5;
}

// 时间范围查询请求
message TimeRangeRequest {
    string device_id = 1;
    int64 start_time = 2;
    int64 end_time = 3;
}

// 频谱数据序列响应
message SpectrumSequence {
    repeated SpectrumData spectra = 1;
}

// 频谱分析服务
service SpectrumService {
    // 查询历史频谱数据
    rpc GetHistoricalSpectra(TimeRangeRequest) returns (SpectrumSequence);
    
    // 实时频谱流
    rpc StreamSpectra(StreamRequest) returns (stream SpectrumData);
}

message StreamRequest {
    string device_id = 1;
}
```

## 4. 关键模块设计

### 4.1 WASM核心算法模块

**FFT模块 (fft.rs)**：
- 输入：时域采样数组（Vec<f32>）
- 输出：频率点、幅值数组
- 功能：复数FFT、幅值计算、汉宁窗

**小波变换模块 (wavelet.rs)**：
- 输入：时域采样数组、小波基函数
- 输出：时频矩阵
- 功能：连续小波变换、尺度离散化

### 4.2 后端MQTT订阅模块

- 主题格式：`sensors/{device_id}/vibration`
- 消息格式：JSON序列化的VibrationData
- 处理流程：接收 → 解析 → 存入DB → WebSocket广播

### 4.3 前端3D瀑布图渲染

- X轴：频率 (Hz)
- Y轴：时间/帧索引
- Z轴：幅值 (dB)
- 着色方案：幅值映射到颜色渐变
- 交互：OrbitControls 旋转/缩放

## 5. 部署架构

### Docker Compose服务编排

1. **mosquitto**：MQTT Broker，端口1883
2. **timescaledb**：时序数据库，端口5432
3. **envoy**：gRPC-Web代理，端口8080
4. **backend**：Rust后端服务，端口50051(gRPC) + 8081(HTTP/WebSocket)
5. **frontend**：Vite开发服务器，端口3000

## 6. 开发与构建流程

### 6.1 WASM构建
```bash
cd wasm-core
wasm-pack build --target web --out-dir ../frontend/src/wasm/pkg
```

### 6.2 gRPC代码生成
- Rust后端：prost + tonic-build
- 前端：protoc-gen-grpc-web

### 6.3 数据库初始化
- 执行schema.sql创建超表
- 配置TimescaleDB扩展
