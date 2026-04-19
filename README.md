# Sans-IO：业务逻辑与 IO 完全分离

## 什么是 Sans-IO？

**核心思想**：将协议/业务逻辑与输入输出（IO）操作彻底分离。

```rust
// ❌ 传统做法：业务逻辑和 IO 混在一起
fn handle_request(mut stream: TcpStream) {
    let request = stream.read(&mut buf).unwrap();  // IO + 业务混合
    let response = process(request);
    stream.write_all(&response).unwrap();
}

// ✅ Sans-IO：业务逻辑完全独立
fn process(request: Request) -> Response {  // 纯逻辑，无 IO
    match request {
        Request::Add(a, b) => Ok(a + b),
        // ...
    }
}
// IO 层由调用者提供，业务逻辑不关心
```

---

## 核心原则

1. **不关心数据来源**：业务逻辑只处理数据，不关心来自何处（网络、文件、内存）
2. **不关心 IO 模型**：同一逻辑可用于同步、异步、阻塞、非阻塞
3. **不关心序列化格式**：数据结构支持序列化，但不硬编码特定格式
4. **可测试性优先**：直接测试业务逻辑，无需 mock 网络/异步运行时

---

## 项目结构

```
what-is-sansio/
├── src/
│   ├── lib.rs              # 分层导出
│   ├── protocol.rs         # 核心：纯业务逻辑（无 IO、无序列化代码）
│   └── codec.rs            # IO 层辅助：编解码实现（不属于核心）
└── examples/
    ├── local_sync.rs       # 本地同步调用
    ├── local_async.rs      # 本地异步调用
    ├── remote_sync.rs      # 远程同步调用（TCP）
    └── remote_async.rs     # 远程异步调用
```

---

## 为什么 codec.rs 不在 protocol.rs？

**序列化格式是实现细节，不应由协议层硬编码。**

```
protocol.rs  →  Request/Response + Calculator（纯逻辑）
codec.rs     →  编解码辅助工具（bincode + 文本协议）
examples     →  选择使用哪个 codec 或自定义格式
```

**codec.rs 提供的选择**：
- `encode_request()` - bincode（二进制，紧凑高效）
- `encode_request_text()` - 文本协议（如 "ADD:10,5\n"，可读性强）
- 自定义格式 - 用户可选择 JSON、protobuf 等

---

## 四个示例对比

| 示例 | IO 位置 | IO 模型 | 运行时 | Calculator 代码改动 |
|------|---------|---------|--------|-------------------|
| `local_sync` | 无 | 无 | 无 | **无** |
| `local_async` | 本地 channel | 异步 | tokio | **无** |
| `remote_sync` | 网络 TCP | 同步阻塞 | 无 | **无** |
| `remote_async` | 网络 TCP | 异步非阻塞 | tokio | **无** |

**结论**：无论 IO 如何变化，核心业务逻辑（`Calculator::process`）完全不变。

---

## 运行示例

```bash
# 本地同步 - 最简单
cargo run --example local_sync

# 本地异步
cargo run --example local_async

# 远程同步（两个终端）
cargo run --example remote_sync server
cargo run --example remote_sync client

# 远程异步（两个终端）
cargo run --example remote_async server
cargo run --example remote_async client
```

---

## Sans-IO 的优势

### 可测试性

```rust
#[test]
fn test_add() {
    let mut calc = Calculator::new();
    assert_eq!(calc.process(Request::Add(2, 3)), Ok(5));
    // 无需 mock 网络、异步运行时、序列化库
}
```

### 技术栈独立性

业务逻辑不依赖：
- 特定的异步运行时（tokio、async-std、smol）
- 特定的网络库（std::net、tokio::net）
- 特定的序列化格式（JSON、bincode、protobuf）

### 渐进式迁移

从同步迁移到异步，业务逻辑代码零改动：
```rust
let response = calc.process(request);  // 同步和异步版本完全相同
```

---

## 适用场景

**适合**：
- 网络协议实现（HTTP、Redis、WebSocket）
- 需要高度可测试的代码
- 需要支持多种 IO 模型的库
- 跨平台/跨运行时复用

**不适合**：
- 简单脚本（过度设计）
- IO 逻辑极简单的应用
- 性能极度敏感的场景（抽象层有轻微开销）

---

## 核心价值

| 传统方式 | Sans-IO |
|---------|---------|
| 业务逻辑与 IO 耦合 | 完全独立 |
| 测试需要 mock IO | 直接测试 |
| 切换 IO 需重构 | 零改动 |
| 绑定特定序列化格式 | 自由选择 |

**本项目展示了**：相同的 Calculator 代码在四种 IO 场景下零改动运行。

这就是 Sans-IO 的力量：**关注点分离 → 可测试 → 可组合 → 灵活切换**。