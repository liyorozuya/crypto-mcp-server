# 测试分类说明

本项目测试按照 **UT (Unit Test)** 和 **ST (System Test)** 进行分类组织。

## 📁 目录结构

```
src/tests/
├── mod.rs              # 测试模块入口
├── unit/               # 单元测试 (UT)
│   ├── mod.rs
│   ├── config_test.rs
│   ├── constants_test.rs
│   ├── error_test.rs
│   ├── types_test.rs
│   ├── dex_test.rs
│   └── services_test.rs
└── system/             # 系统测试 (ST)
    ├── mod.rs
    └── server_e2e_test.rs
```

## 🔬 UT (Unit Test) - 单元测试

**位置**: `src/tests/unit/`

**特点**:
- ✅ **快速**: 毫秒级执行速度
- ✅ **隔离**: 不依赖外部资源（网络、数据库）
- ✅ **独立**: 可并行运行，互不影响
- ✅ **Mock**: 使用模拟对象替代外部依赖

**测试内容**:
- 配置解析 (`config_test.rs`)
- 常量验证 (`constants_test.rs`)
- 错误处理 (`error_test.rs`)
- 类型转换 (`types_test.rs`)
- DEX 逻辑 (`dex_test.rs`)
- 服务层纯函数 (`services_test.rs`)

**运行方式**:
```bash
# 运行所有单元测试
cargo test

# 运行特定单元测试文件
cargo test unit::config_test

# 运行特定测试
cargo test test_config_missing_rpc_url
```

## 🚀 ST (System Test) - 系统测试

**位置**: `src/tests/system/`

**特点**:
- 🔄 **端到端**: 测试完整业务流程
- 🌐 **真实环境**: 使用真实的外部依赖（Ethereum RPC）
- 🔗 **集成**: 验证多个模块协同工作
- ⏱️ **较慢**: 需要真实网络调用

**测试内容**:
- MCP 服务器端到端测试 (`server_e2e_test.rs`)
- 完整的工具调用流程验证
- 真实 RPC 交互测试

**运行方式**:
```bash
# 运行系统测试（需要设置 ETH_RPC_URL）
ETH_RPC_URL=https://eth.llamarpc.com cargo test -- --include-ignored

# 运行特定系统测试
cargo test test_get_server_info_e2e -- --include-ignored
```

## 📊 测试统计

当前测试数量：
- **UT**: 33 个单元测试 ✅
- **ST**: 4 个系统测试（占位，需要实现）⚠️

## 🎯 测试金字塔

```
        /\
       /ST\      ← 少量系统测试（端到端验证）
      /----\
     /  IT  \    ← 中等集成测试（模块间交互）
    /--------\
   /    UT    \  ← 大量单元测试（快速、隔离）
  /------------\
```

## 📝 添加新测试

### 添加单元测试
1. 在 `src/tests/unit/` 目录下创建或修改测试文件
2. 确保测试是纯函数，无外部依赖
3. 在 `src/tests/unit/mod.rs` 中注册模块

### 添加系统测试
1. 在 `src/tests/system/` 目录下创建测试文件
2. 使用 `#[tokio::test]` 和 `#[ignore]` 标记
3. 在 `src/tests/system/mod.rs` 中注册模块
4. 确保测试文档说明所需的环境变量

## 🔍 测试最佳实践

1. **单元测试优先**: 大部分功能应该通过单元测试覆盖
2. **系统测试补充**: 关键业务流程需要系统测试验证
3. **Mock 外部依赖**: 单元测试中避免真实网络调用
4. **清晰命名**: 测试函数名应该描述测试内容
5. **独立运行**: 每个测试应该可以独立运行

