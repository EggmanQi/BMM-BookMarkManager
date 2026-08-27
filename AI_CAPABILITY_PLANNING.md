# BMM AI 能力集成讨论总结

**日期**: 2026-08-27  
**状态**: 讨论阶段（未实施）  
**决策**: 暂不实施，保留规划供后续参考

---

## 背景

BMM-BookMarkManager 当前功能完善（书签检测、删除同步、UI 优化），但缺少智能能力。讨论了三个 AI 增强方向：

1. **A: 智能分类与标签** - 自动分类书签、提取关键词
2. **B: 内容摘要与搜索** - 生成摘要、语义搜索
3. **D: 阅读推荐系统** - 推荐遗忘的好书签

---

## 关键问题与解答

### Q1: 智能分类技术上可行吗？目前删除功能还不算稳定

**✅ 完全可行，且与删除功能独立。**

**理由：**
1. **技术解耦**：
   - 删除功能：读写操作（修改 Chrome 书签）
   - AI 分类：只读操作（分析书签元数据）
   - → 两者完全独立，互不影响

2. **删除功能现状**（基于代码分析）：
   - 架构：Tauri Desktop → HTTP Server (localhost:37521) → Chrome Extension
   - 稳定性：中等（依赖 Extension 持续运行，2-30 秒延迟）
   - 保护措施：30 秒超时、错误重试
   - **结论**：分类功能不受删除稳定性影响

3. **技术就绪度**：
   ```rust
   ✅ 数据完整：name, url, last_scanned, status_code, is_dead
   ✅ 配置系统：支持环境变量（可新增 BMM_AI_API_KEY）
   ✅ 扩展点：可在 src-tauri/src/lib.rs 新增 Tauri 命令
   ✅ HTTP 客户端：已有 reqwest 依赖
   ```

4. **成本估算**：
   - 500 个书签 × 30 tokens = 15k tokens
   - Claude Sonnet 3.5: ~$0.12（一次性）
   - 分类结果缓存，无重复成本

**实施建议**：
- 阶段 1: 先实现 AI 分类（低风险，只读）
- 阶段 2: 优化删除功能（独立进行）
- 阶段 3: 基于分类结果增强删除流程（如"批量删除某类书签"）

---

### Q2: 内容摘要与搜索是否会暴露用户隐私？

**⚠️ 高风险，需要严格的隐私保护策略。**

**三大隐私风险：**

#### 风险 1: URL 暴露
```
公开网站：https://github.com/user/repo     ✅ 可发送到 API
内网地址：http://192.168.1.100/admin       ❌ 敏感
私有文档：https://company.slack.com/...    ❌ 敏感
```

**当前系统无法自动区分公开/私有 URL。** 发送到第三方 API（Claude/GPT）= 数据离开用户设备。

#### 风险 2: 全文抓取
- 目前系统只存储 `name` 和 `url`（无全文内容）
- 要做摘要/语义搜索，需要抓取网页内容
- 抓取可能访问需要登录的页面（Cookies 泄露风险）

#### 风险 3: 向量数据库
- Embedding 向量本身不可逆（低风险）
- 但需要存储原文片段用于显示摘要（中风险）

**隐私保护方案：**

**方案 A：基础版（推荐）**
```rust
// 仅发送标题 + URL 域名（不发送完整 URL）
let safe_data = BookmarkMetadata {
    title: bookmark.name,
    domain: extract_domain(bookmark.url),  // 只发送域名
    // url: bookmark.url  ← 不发送完整 URL
};

call_ai_api(safe_data);
```

**优点**：
- 隐私安全
- 无需复杂的白名单管理

**缺点**：
- 分类准确率可能降低（URL 包含重要信息）

---

**方案 B：域名白名单**
```rust
const PUBLIC_DOMAINS: &[&str] = &[
    "github.com", "stackoverflow.com", "dev.to", "medium.com"
];

fn is_safe_to_analyze(url: &str) -> bool {
    let domain = extract_domain(url);
    
    // 1. 拒绝内网地址
    if is_private_ip(domain) || domain.contains("localhost") {
        return false;
    }
    
    // 2. 只分析白名单域名
    PUBLIC_DOMAINS.contains(&domain)
}
```

**优点**：
- 平衡隐私和准确率

**缺点**：
- 需要维护白名单
- 用户可能有其他公开网站

---

**方案 C：本地化处理（最安全）**
```rust
// 使用 ONNX Runtime + 本地 Embedding 模型
// 数据不离开设备，但需要下载模型（~100MB）

use ort::Session;

let model = Session::builder()?.commit_from_file("model.onnx")?;
let embeddings = model.run(inputs)?;
```

**优点**：
- 完全本地化，零隐私风险
- 无 API 调用成本

**缺点**：
- 模型文件大（100-500MB）
- 性能依赖设备硬件
- 准确率可能低于云端模型

---

**推荐方案：**
1. **MVP 阶段**：方案 A（仅标题+域名），零隐私风险
2. **进阶阶段**：方案 B（域名白名单） + 用户可手动标记"敏感书签"
3. **高级功能**：方案 C（本地模型），供隐私敏感用户选择

---

### Q3: 推荐系统会消耗大量 Token & 需要 Prompt 调整吗？

**💰 是的。成本可控但需要限流；Prompt 调优需要迭代。**

#### Token 成本量化

**场景 1：全量推荐（每次打开应用）**
```
输入：
- 500 书签 × 30 tokens = 15,000 tokens
- Prompt 模板 = ~1,000 tokens
- 总输入 = 16,000 tokens

输出：
- 推荐 5 个书签 + 理由 = ~500 tokens

单次成本（Claude Sonnet 3.5）：
- Input: 16k × $3/MTok = $0.048
- Output: 0.5k × $15/MTok = $0.0075
- 总计: $0.0555/次
```

**频率成本分析：**

| 频率 | 月成本 | 评价 |
|------|--------|------|
| 每天 1 次 | $1.67 | ✅ 可接受 |
| 每天 5 次 | $8.35 | ❌ 太贵 |
| 每周 1 次 | $0.24 | ✅ 很便宜 |

---

**场景 2：增量推荐（仅新增书签）**
```
输入：
- 最近 7 天新增 20 个书签 × 30 tokens = 600 tokens
- 历史推荐上下文 = ~500 tokens
- 总输入 = 1,100 tokens

成本: ~$0.006/次 ✅ 非常便宜
```

---

#### 成本控制策略

**策略 1：结果缓存**
```rust
const CACHE_DURATION: u64 = 24 * 3600; // 24 小时

#[tauri::command]
async fn get_recommendations() -> Result<Vec<Recommendation>, String> {
    // 检查缓存
    if let Some(cached) = load_cached_recommendations() {
        if cached.timestamp > now() - CACHE_DURATION {
            return Ok(cached.recommendations);
        }
    }
    
    // 缓存未命中，调用 AI
    let recs = call_ai_for_recommendations().await?;
    save_to_cache(&recs);
    Ok(recs)
}
```

**策略 2：限流**
```rust
static LAST_RECOMMENDATION: LazyLock<Mutex<u64>> = LazyLock::new(|| Mutex::new(0));

if *LAST_RECOMMENDATION.lock().unwrap() > now() - 6 * 3600 {
    return Err("请 6 小时后再试".into());
}
```

**策略 3：增量更新**
```rust
// 仅分析新增/修改的书签
let new_bookmarks = bookmarks.iter()
    .filter(|b| b.last_scanned > last_recommendation_time)
    .collect();
```

---

#### Prompt 调优挑战

**问题 1：用户偏好差异**
```
技术用户：更关心技术文档、工具、教程
生活用户：更关心新闻、娱乐、购物
混合用户：两者都有
```

**解决方案：**
```rust
// 基于历史行为推断用户偏好
fn infer_user_preference(history: &[HistoryEntry]) -> UserType {
    let tech_ratio = count_tech_bookmarks(history) / history.len();
    if tech_ratio > 0.7 {
        UserType::Technical
    } else if tech_ratio < 0.3 {
        UserType::Lifestyle
    } else {
        UserType::Mixed
    }
}

// 动态 Prompt
fn build_recommendation_prompt(user_type: UserType) -> String {
    match user_type {
        UserType::Technical => "这是一个技术用户，推荐编程、工具...",
        UserType::Lifestyle => "这是一个生活用户，推荐新闻、娱乐...",
        _ => "混合推荐..."
    }
}
```

---

**问题 2：推荐质量不稳定**
- 需要 3-5 次迭代才能稳定
- 不同批次推荐可能重复
- 推荐理由可能不准确

**解决方案：Few-shot Prompt + 结构化输出**
```rust
const EXAMPLE_RECOMMENDATIONS: &str = r#"
示例输入：
[{"name": "Rust Book", "last_scanned": 1672531200}]

示例输出：
{
  "recommendations": [
    {
      "url": "...",
      "reason": "你最近没访问 Rust 文档，可以复习一下"
    }
  ]
}
"#;

// JSON Schema 约束
let schema = json!({
    "type": "object",
    "properties": {
        "recommendations": {
            "type": "array",
            "items": {
                "properties": {
                    "url": {"type": "string"},
                    "reason": {"type": "string", "maxLength": 100}
                }
            }
        }
    }
});
```

---

#### 推荐方案（成本优化版）

**混合推荐系统（规则引擎 + 按需 LLM）：**

```rust
// 1. 规则引擎（免费，主要）
fn rule_based_recommendations(bookmarks: &[Bookmark]) -> Vec<Recommendation> {
    let mut recs = vec![];
    
    // 规则 1: 最近添加但未访问
    recs.extend(bookmarks.iter()
        .filter(|b| b.last_scanned.is_none())
        .take(3));
    
    // 规则 2: 时间久远的书签（提醒重温）
    recs.extend(bookmarks.iter()
        .filter(|b| b.last_scanned < 90_days_ago)
        .take(2));
    
    // 规则 3: 同类别的其他书签（基于 AI 分类结果）
    // ...
    
    recs
}

// 2. LLM 增强（按需，辅助）
#[tauri::command]
async fn get_personalized_recommendations() -> Result<Vec<Recommendation>, String> {
    // 仅在用户点击"个性化推荐"按钮时调用
    // 每天限制 1 次
    // 使用增量模式（仅分析新增书签）
    
    if clicks_today > 1 {
        return Err("今日已达上限".into());
    }
    
    let new_bookmarks = get_bookmarks_since_last_recommendation();
    let ai_recs = call_ai_for_recommendations(new_bookmarks).await?;
    Ok(ai_recs)
}
```

**成本对比：**

| 方案 | 月成本 | 优点 | 缺点 |
|------|--------|------|------|
| 纯规则引擎 | $0 | 免费、快速 | 推荐质量一般 |
| 全量 LLM（每天） | $1.67 | 质量高 | 成本高 |
| 混合方案 | ~$0.50 | 平衡成本和质量 | 需要调优规则 |

**推荐：混合方案** ✅

---

## 推荐实施路线

### 阶段 1: 智能分类（MVP，推荐）

**优先级**: ⭐⭐⭐⭐⭐  
**工作量**: 2-3 天  
**成本**: ~$0.12（一次性）

**功能范围：**
- 自动分类书签到预定义类别（技术/生活/娱乐/工作/其他）
- 提取关键词标签
- UI 上显示分类结果，支持手动调整

**技术方案：**
```rust
// 新增文件
src-tauri/src/ai_classifier.rs   // AI 分类模块

// 修改文件
src-tauri/src/lib.rs              // 新增 classify_bookmarks 命令
src-tauri/frontend/index.html     // 添加"智能分类"按钮
src/config.rs                     // 添加 AI API key 配置

// 配置示例（.env）
BMM_AI_API_KEY=sk-ant-...
BMM_AI_MODEL=claude-sonnet-3-5-20241022
BMM_AI_BATCH_SIZE=10
```

**验证标准：**
- ✅ 500 个书签分类完成，成本 < $0.15
- ✅ 分类准确率 > 85%
- ✅ 用户可手动调整分类
- ✅ 重启应用后分类结果仍在

---

### 阶段 2: 隐私安全的搜索（可选）

**优先级**: ⭐⭐⭐  
**工作量**: 1 天  
**成本**: $0（无 API 调用）

**前置条件**: 阶段 1 完成

**功能范围：**
- 基于分类标签的快速搜索
- 标题模糊匹配
- **不做全文分析**（避免隐私风险）

**技术方案：**
```javascript
// 纯前端实现，无需 AI
function searchBookmarks(query) {
    return bookmarks.filter(b => 
        b.name.includes(query) ||         // 标题匹配
        b.tags.some(t => t.includes(query)) || // 标签匹配
        b.category.includes(query)        // 分类匹配
    );
}
```

---

### 阶段 3: 混合推荐系统（可选）

**优先级**: ⭐⭐  
**工作量**: 2 天  
**成本**: ~$0.50/月

**前置条件**: 阶段 1 完成

**功能范围：**
- 每周推荐 5 个"可能遗忘的好书签"
- 基于时间、分类、用户行为
- 规则引擎（主要）+ LLM 增强（辅助）

---

## 关键决策点（待确认）

### 决策 1: API Key 管理

**选项 A：用户自己配置**
- ✅ 零成本，用户控制
- ❌ 配置门槛高

**选项 B：项目提供免费额度**
- ✅ 用户体验好
- ❌ 需要后端服务 + 成本管理

**推荐**: 选项 A（用户自己配置） + 详细配置指南

---

### 决策 2: 分类粒度

**选项 A：两级分类**
- 示例：`技术 > Web开发 > React`
- ✅ 精细
- ❌ LLM 可能出错

**选项 B：单级分类 + 标签**
- 示例：`技术`，标签：`[React, JavaScript, 前端]`
- ✅ 简单，标签灵活
- ❌ 分类粗糙

**推荐**: 选项 B（单级 + 标签）

---

### 决策 3: 隐私边界

**选项 A：仅发送标题**
- ✅ 隐私安全
- ❌ 准确率降低

**选项 B：域名白名单**
- ✅ 平衡隐私和准确率
- ❌ 需要维护白名单

**选项 C：用户明确授权**
- ✅ 用户控制
- ❌ 交互复杂

**推荐**: 选项 B（域名白名单） + 用户可手动标记"敏感书签"

---

## 风险缓解

| 风险 | 缓解策略 |
|------|---------|
| API 调用失败 | 降级到基于 URL 域名的简单分类 |
| 成本超支 | 限流 + 结果缓存 + 增量更新 |
| 分类不准确 | 用户手动调整 + 反馈学习 |
| 隐私泄露 | 域名白名单 + 用户授权 + 本地模型选项 |
| LLM 幻觉 | 结构化输出 + JSON Schema 约束 |
| 删除功能干扰 | 完全解耦，分类为只读操作 |

---

## 代码扩展点（参考）

基于代码分析，AI 功能的集成点：

**1. 新增 Tauri 命令**
```rust
// 文件：src-tauri/src/lib.rs line 596-608

#[tauri::command]
async fn classify_bookmarks(
    bookmarks: Vec<BookmarkStatus>
) -> Result<Vec<ClassificationResult>, String> {
    // 调用 AI API 分类
}

// 注册命令
.invoke_handler(tauri::generate_handler![
    get_aggregated_bookmarks,
    classify_bookmarks,  // 新增
    // ...
])
```

**2. 数据获取接口（已有）**
- `/get_aggregated_bookmarks` → 所有书签 + 最新检测结果
- `/get_scan_history_detail(id)` → 单次扫描详细数据
- `/get_scan_history` → 历史摘要列表

**3. 可用数据字段**

| 字段 | 类型 | 用途 |
|------|------|------|
| `name` | String | 书签标题分析 |
| `url` | String | URL 模式识别、分类 |
| `status_code` | u16 | 错误模式分析 |
| `is_dead` | bool | 链接健康状态 |
| `last_scanned` | u64 | 扫描频率分析 |

---

## 下一步行动（待定）

1. **立即实施**：
   - ❌ 暂不实施（当前决定）
   
2. **需要确认的问题**：
   - API Key 配置方式（UI 还是环境变量？）
   - 分类标准（预定义类别还是 LLM 自由生成？）
   - UI 集成点（在哪里触发分类？）
   - 隐私政策（是否明确告知用户哪些数据会发送到 API？）

3. **参考文档**：
   - 详细技术规划：`.claude/plans/greedy-skipping-raven.md`
   - 代码分析报告：由 Explore agent 生成（已集成在规划中）

---

## 总结

**推荐优先级：**
1. ⭐⭐⭐⭐⭐ **阶段 1（智能分类）**：技术可行，成本低，风险小
2. ⭐⭐⭐ **阶段 2（搜索增强）**：基于分类结果，无额外成本
3. ⭐⭐ **阶段 3（智能推荐）**：可选，成本可控但需调优

**关键原则：**
- **隐私优先**：仅发送公开域名，敏感书签用户标记
- **成本可控**：结果缓存 + 限流 + 增量更新
- **渐进增强**：先实现基础分类，再扩展高级功能
- **与删除功能解耦**：分类是只读操作，不影响删除稳定性

---

**文档创建日期**: 2026-08-27  
**最后更新**: 2026-08-27  
**状态**: 讨论完成，暂不实施
