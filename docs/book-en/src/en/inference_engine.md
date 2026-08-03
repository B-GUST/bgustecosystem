# 🚀 Advanced Inference Engine (PagedAttention & RadixAttention)

The **`bgustforge`** inference engine combines industry-leading techniques into a pure, lightweight Rust binary:

---

## 1. 📄 PagedAttention (`paged_kv_cache.rs`)
Inspired by **vLLM**, PagedAttention manages KV-Cache memory using OS virtual memory principles.
- **Virtual Blocks**: Dynamically allocates 16-token physical blocks on-demand.
- **Zero Fragmentation**: Eliminates 60-80% VRAM/RAM waste.

---

## 2. 🌲 RadixAttention (`radix_attention.rs`)
Inspired by **SGLang**, RadixAttention uses a Radix Tree to index pre-computed KV-Caches for shared agent system prompts in `bgustswarm`.
- **0 ms Pre-Fill Latency**: Analyst, Strategist, Creator, and Critic agents share cached prefixes seamlessly.
