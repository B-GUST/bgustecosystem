# 🚀 Motor de Inferencia Avanzado (PagedAttention & RadixAttention)

El motor de inferencia de la **`bgustforge`** combina las cuatro mayores innovaciones de la industria en un binario nativo en Rust libre de sobrecarga:

---

## 1. 📄 PagedAttention (`paged_kv_cache.rs`)
Inspirado en **vLLM**, PagedAttention administra la memoria del KV-Cache como la memoria virtual de un Sistema Operativo.
- **Bloques Virtuales**: Asigna bloques físicos de 16 tokens bajo demanda.
- **Cero Fragmentación**: Elimina el 60-80% del desperdicio de VRAM/RAM.

---

## 2. 🌲 RadixAttention (`radix_attention.rs`)
Inspirado en **SGLang**, RadixAttention utiliza un Árbol Radix para indexar el KV-Cache de losSystem Prompts compartidos entre los agentes de `bgustswarm`.
- **Pre-Fill Latency 0 ms**: Los agentes Analista, Estratega, Creador y Crítico comparten el contexto precalculado sin duplicar memoria.
