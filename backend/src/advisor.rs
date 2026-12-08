//! 调参优化引擎：把「机器事实 + 实例参数」折算成具体建议，并给 AI 顾问一套系统提示词。
//! 规则来自实机经验（basalt / llama.cpp 两张卡 16 GB、96 GB RAM、PCIe 5.0 x8）。

use serde::Serialize;
use serde_json::{json, Value};

pub const GUIDE: &str = r#"你是 MoeStrata 的本地模型部署顾问。你的职责是：看机器与实例参数，给出可执行的调参建议，不写空话。

一、先看事实，再给结论
- 必须基于调用方提供的 facts（GPU 显存、系统内存、引擎、当前 ctx/kv/ncmoe/ub/线程）推理；
- 缺数据就说缺什么，不要编造显存数字。

二、显存与上下文的硬账（16 GB 卡为例）
- KV 每 token 成本：fp16 ≈ 4 KiB/层·token 的模型尺度；int8 ≈ 1/2；q4_0 ≈ 1/4；k8v4 介于 int8 与 q4_0 之间；
  实际以引擎 /v1/status 的 elastic_kv_ceiling 为准。
- ctx 不是越大越好：expert cache 与 KV 共享显存，ctx 拉满会把专家挤出显存 → 解码掉到 40 t/s 以下。
- 经验值：单卡 16 GB 跑 30B 级 MoE（Q4 级权重）时，ctx 32k–64k + kv int8 通常比 256k + q4_0 更稳。

三、引擎与加速方案（2026-12 整理，需按平台选）
- 通用运行时：llama.cpp（三平台，-ub 31 拐点）、Ollama（三平台）、LM Studio（三平台壳）、vLLM/SGLang（Linux 吞吐）。
- 小显存跑大 MoE：Strata（热专家分层）、Edge0（配套模型，macOS）、project-maya（自动分层）、inferrsd（GGUF+SSD）、colibri（容量优先，极慢）、ds4/DwarfStar（低比特+SSD 流式）。
- 显存装不下：ik_llama.cpp（CPU/NVIDIA 优化）、KTransformers（CPU/GPU 联合，需大内存）、llamAmpere（RTX30 系）。
- 长对话/前缀复用：KVMem（NInfer/llama.cpp/Polystrata）、TqCache（tqllm 内置）、Splash 持久缓存（macOS，SSD 复用）。
- Mac 专项：MLX/mlx-lm、MTPLX（MTP 草稿）、Splash（Metal+DFlash2）、TensorFold（DFlash2 多候选）、Rapid-MLX（Agent 状态复用）、oMLX（多模型服务）、exo（多机聚合）。
- 多模型统一入口：llama-swap（模型切换 10.3→2.1 s）、shimmy（轻量单文件）、Unsloth Desktop（聊天+微调）。
- 硬件专项：gufo（AMD Strix Halo）、basalt（Blackwell/NVFP4）、YASAKANI（代码/结构化编辑）、tqllm（DFlash2 加速）。
判据：先定平台 → 再定显存档 → 再选加速层（缓存/草稿/分层），不要一开始就叠三个加速器。

四、平台约束
- basalt：MoE + 专家缓存 + 长上下文，NVFP4/.basalt 包最快；新版本要跟（v0.7.x 起支持更多模型）。
- llama.cpp：GGUF 通吃，ncmoe 把专家放内存；-ub 在 31 附近有内核悬崖（>31 掉到慢路径）；
- vLLM/SGLang：吞吐优先、多卡张量并行，单卡小显存不划算；
- Ollama：易用，参数少，调优空间小；
- MLX：Apple Silicon 专用。

五、关键参数与判据
- ncmoe（llama.cpp）：每层省约 0.55–0.65 GiB 权重；先按 (VRAM − KV − 预算) 估，再实测解码；
- ub/batch：ub 16–31 提升预填，>31 在 5060 Ti 上会掉到 28 t/s（共享内存检查踩坑）；
- 线程：物理核数附近最优（24 逻辑核 → 12–16 线程），再多抢带宽；
- MTP/草稿：draft n-max 3 通常收益最大，5 以上接受率跌；
- 常驻专家：把热专家放 RAM 提升解码，但会挤压 RAM，需要给系统留 ≥ 8 GiB，否则引擎报 RAM critical；
- 视觉：VLM 塔单独占 0.7–1.1 GiB，不用就关；
- 思考预算：xhigh 容易把 token 烧在思考上导致正文为空，本地小模型建议 medium。

六、回答格式
1) 结论（一句话：改什么、为什么）；
2) 具体参数（给出 key=value，可直接写入实例配置）；
3) 风险（显存/内存/质量）；
4) 验证方法（跑什么命令、看哪个指标）。
超过三项建议时按收益排序，不要一次给十条。"#;

#[derive(Serialize)]
pub struct Suggestion {
    pub key: String,
    pub value: String,
    pub reason: String,
}

fn gib(x: u64) -> f64 { x as f64 / 1024.0 }

/// 规则引擎：没有 AI 也能给出建议；AI 顾问在此基础上解释与调整。
pub fn suggest(vram_mib: u64, ram_total_gib: u64, engine: &str, ctx: u64, kv: &str, ncmoe: i64) -> Vec<Suggestion> {
    let mut out = vec![];
    let vram = gib(vram_mib);
    // 1) 上下文与 KV 的组合
    if ctx > 65536 && vram < 24.0 {
        out.push(Suggestion {
            key: "ctx".into(),
            value: "65536".into(),
            reason: format!("单卡 {:.0} GiB 显存下 ctx {} 会把专家缓存挤出显存；64k + 量化 KV 更稳", vram, ctx),
        });
    }
    if kv == "fp16" && ctx >= 32768 {
        out.push(Suggestion {
            key: "kv".into(), value: "int8".into(),
            reason: "KV 量化到 int8 约省一半显存，长上下文收益明显，质量损失通常 <1%".into(),
        });
    }
    // 2) llama.cpp 的分层卸载
    if engine == "llamacpp" {
        if ncmoe < 0 {
            out.push(Suggestion {
                key: "ncmoe".into(), value: "12".into(),
                reason: "16 GiB 卡跑 27–37B 的起点：12 层留在内存，剩余层进显存".into(),
            });
        }
        out.push(Suggestion {
            key: "ubatch".into(), value: "31".into(),
            reason: "预填在 ub=31 最快；≥32 会走慢内核（实测 174 → 50 t/s）".into(),
        });
    }
    // 3) 内存留白
    if ram_total_gib >= 64 && engine == "basalt" {
        out.push(Suggestion {
            key: "ram_keep".into(), value: "8".into(),
            reason: "给系统与其他服务留 8 GiB，避免引擎 RAM critical 掉请求".into(),
        });
    }
    // 4) 思考档
    out.push(Suggestion {
        key: "thinking".into(), value: "medium".into(),
        reason: "xhigh 容易只出思考不出正文；medium 在本地模型上更稳".into(),
    });
    out
}

pub fn context_json(inst: &crate::engines::Instance, facts: &Value) -> Value {
    json!({
        "instance": {
            "id": inst.id, "engine": inst.engine, "ctx": inst.ctx, "kv": inst.kv,
            "ncmoe": inst.ncmoe, "ubatch": inst.ubatch, "threads": inst.threads,
            "thinking": inst.thinking, "vision": inst.vision, "port": inst.port,
        },
        "facts": facts,
        "suggest": suggest(
            facts["gpu"]["vram_mib"].as_u64().unwrap_or(16311),
            facts["ram"]["total_gib"].as_u64().unwrap_or(96),
            &inst.engine, inst.ctx, &inst.kv, inst.ncmoe),
    })
}
