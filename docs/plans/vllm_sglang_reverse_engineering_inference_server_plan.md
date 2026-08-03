# Plan de Ingeniería Inversa: vLLM & SGLang para Servidor de Inferencia Ultraligero en Rust

**Estado**: PROPOSED ARCHITECTURE & REVERSE ENGINEERING BLUEPRINT  
**Fecha**: 2026-08-02  
**Autor**: Antigravity AI & B-GUST Engineering  
**Referencia GCC**: Decisión D014 / Commit C056  
**Repositorios Analizados**: `vllm-project/vllm` & `sgl-project/sglang`  

---

## 1. Resumen Ejecutivo y Motivación

Actualmente, entornos locales confían en binarios monolíticos como `llama.cpp`. Sin embargo, cuando se ejecutan **enjambres multi-agente** (como `bgustswarm` o `aiyoucli`), `llama.cpp` sufre de duplicación masiva de contexto y fragmentación de VRAM.

Al aplicar **ingeniería inversa** a las tripas de **vLLM** y **SGLang**, abstraemos sus dos avances matemáticos y arquitectónicos fundamentales para integrarlos nativamente en Rust dentro del ecosistema B-GUST (en la `bgustforge` o como un microservicio de inferencia de alto rendimiento):

1. **vLLM -> PagedAttention**: Gestión de memoria KV-Cache en bloques virtuales (páginas) tipo Sistema Operativo. Elimina el 60-80% del desperdicio de memoria VRAM/RAM.
2. **SGLang -> RadixAttention**: Árbol de prefijos (Radix Tree) para reutilización de KV-Cache de System Prompts entre agentes. Reduce el tiempo de pre-fill a **0 milisegundos** para agentes que comparten instrucciones de sistema.

---

## 2. Desglose Técnico de Ingeniería Inversa

```
+-------------------------------------------------------------------------------+
|                     Avances de vLLM y SGLang en Rust                          |
+---------------------------------------+---------------------------------------+
|            vLLM: PagedAttention       |         SGLang: RadixAttention        |
+---------------------------------------+---------------------------------------+
| • Divide la memoria KV-Cache en       | • Mantiene un Radix Tree de prefijos  |
|   bloques fijos (ej. 16/32 tokens).   |   de tokens en memoria latente.       |
| • Asigna páginas físicas bajo demanda | • Si 4 agentes usan el mismo System   |
|   sin requerir espacio contiguo.      |   Prompt, el pre-fill se calcula 1    |
| • Habilita Continuous Batching nativo |   sola vez y se comparte al 100%.     |
+---------------------------------------+---------------------------------------+
```

---

### **A. vLLM: PagedAttention (Paginación de Memoria Virtual)**

En motores convencionales, se reserva memoria continua para el contexto máximo ($L_{max}=4096$). Si la secuencia solo genera 100 tokens, el 97% de la memoria queda inmovilizada.

**Mecánica PagedAttention en Rust**:
- `BlockTable`: Tabla de asignación que mapea bloques lógicos de tokens a bloques físicos en VRAM (o RAM del sistema).
- `BlockAllocator`: Gestor de páginas dinámico libre de fragmentación externa.

```rust
pub struct MemoryBlock {
    pub block_id: usize,
    pub token_capacity: usize, // 16 tokens por bloque
    pub ref_count: usize,       // Conteo de referencias para compartir páginas
}

pub struct PagedKvCache {
    pub block_size: usize,
    pub free_blocks: Vec<usize>,
    pub block_table: HashMap<String, Vec<usize>>, // request_id -> bloques físicos
}
```

---

### **B. SGLang: RadixAttention (Caché de Prefijos para Enjambres)**

En el enjambre `bgustswarm`, los agentes Analista, Estratega, Creador y Crítico comparten el **mismo Perfil Metacognitivo y reglas de oro de 5 dimensiones** (~1,500 tokens).

**Mecánica RadixAttention en Rust**:
- Se almacena un árbol Radix donde cada nodo representa una secuencia de tokens y su correspondiente tensor KV-Cache pre-calculado.
- Cuando llega una petición con el mismo System Prompt, el árbol detecta la coincidencia exacta del nodo raíz y **salta el 100% de la fase de pre-fill**, pasando directamente a la generación de respuesta.

```rust
pub struct RadixNode {
    pub prefix_tokens: Vec<u32>,
    pub physical_blocks: Vec<usize>,
    pub children: HashMap<u32, Arc<RadixNode>>,
}
```

---

## 3. Matriz de Sinergia: La Cuádruple Corona de Inferencia B-GUST

Uniendo las 4 técnicas de ingeniería inversa en un único servidor nativo en Rust:

```
┌────────────────────────────────────────────────────────────────────────┐
│               CUÁDRUPLE CORONA DE INFERENCIA EN RUST                   │
├────────────────────────────────────────────────────────────────────────┤
│ 1. Unsloth   ► Derivación manual de gradientes & Fused Kernels 4-bit   │
│ 2. Colibri   ► Disk-Streaming de expertos MoE vía mmap2 + SIMD AVX2    │
│ 3. vLLM      ► PagedAttention (Paginación KV-Cache sin fragmentar)   │
│ 4. SGLang    ► RadixAttention (Caché de prefijos compartida)          │
└────────────────────────────────────────────────────────────────────────┘
```

---

## 4. Diseño Arquitectónico del Servidor de Inferencia Ultraligero

El microservicio estará diseñado bajo el principio de **cero grasa**:
- **Sin interfaz web ni UIs pesadas**: Binario Axum/gRPC puro y ultra-rápido.
- **Formato de Salida Limpio**: Endpoint `/v1/chat/completions` (OpenAI compatible) y conector MCP nativo.
- **Multi-Modalidad Ligera**: Capacidad de procesar embeddings de imagen (mediante el parser de `bgustreadimg`) y texto en un solo paso.

---

## 5. Plan de Implementación Fase por Fase

- [ ] **Fase 1: Motor PagedAttention en Rust**: Implementar `PagedKvCache` y `BlockAllocator` en `bgustforge`.
- [ ] **Fase 2: Árbol RadixAttention**: Implementar la caché de prefijos compartida para acelerar prompts de enjambres de agentes.
- [ ] **Fase 3: Integración de Serving HTTP/gRPC/MCP**: Exponer el servidor de inferencia sin fricción en el ecosistema B-GUST y para clientes externos.
- [ ] **Fase 4: Benchmark y Verificación**: Validar reducción de memoria VRAM y latencia cero de pre-fill en `bgustcli e2e`.
