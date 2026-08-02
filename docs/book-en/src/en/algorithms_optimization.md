# Algorithm Consolidation & Efficient Training/Inference

This chapter documents the latest architectural updates in **`bgustecosystem`**, focusing on microservice consolidation and the integration of hardware optimization techniques inspired by **Unsloth** and **Colibri**.

---

## 1. Layered Separation & Consolidation (`bgustalgorithms`)

To enforce a strict hexagonal design and clean separation of concerns:
- **`bgustalgorithms`**: Dedicated microservice hosting **13 pure, non-neural algorithms** (BFS, DFS, Greedy Search, Priority Queue, PageRank, HMM Viterbi, Linear Regression, Logistic Regression, Cosine Similarity, Lexicon Sentiment, Nash Equilibrium, Monte Carlo Risk, and MoE Expert Disk-Streaming).
- **`bgusttrainer`**: Isolated exclusively for heavy **Deep Learning** models and neural architectures (BERT, Mamba, ISA, DQN).
- **`bgustsimulator`**: Diagnostic microservice consuming `bgustalgorithms` via REST API.

---

## 2. Low-Resource Inference & Fine-Tuning (Unsloth & Colibri)

### **Manual Autograd Derivation (Unsloth)**
- Instead of relying on heavy autograd graph generation, `bgusttrainer::qlora_manual_autograd` analytically derives gradients for LoRA low-rank adapter matrices $A$ and $B$.
- Freezes the base model in 4-bit NF4, enabling local fine-tuning under **100MB VRAM overhead**.

### **Paged Optimizer (RAM Offloading)**
- AdamW momentum state vectors ($m$ and $v$) are offloaded asynchronously into 14GB system CPU RAM, freeing VRAM for longer sequence lengths.

### **MoE Disk-Streaming (Colibri)**
- Implemented in `bgustalgorithms::moe_expert_streamer`: memory-maps (`mmap2`) quantized 4-bit expert weights from NVMe SSD storage.
- Softmax router selects $Top-K$ experts and executes parallel SIMD matmuls on the AMD Ryzen 5 8645HS CPU using `rayon`.

---

## 3. CLI Orchestration (`bgustcli`)

Subcommands available in `bgustcli`:

```bash
# Lift stack daemons
bgustcli up

# Run low-resource QLoRA step
bgustcli qlora --rank 2 --alpha 16.0 --lr 0.05

# Run MoE disk-streaming inference
bgustcli moe-stream --experts 8 --top-k 2

# Run full E2E demo pipeline
bgustcli e2e
```
