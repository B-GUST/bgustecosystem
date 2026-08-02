# Análisis de Ingeniería Inversa (Unsloth & Colibri) y Plan de Implementación de Inferencia/Entrenamiento Eficiente

**Estado**: APPROVED & PROPOSED FOR IMPLEMENTATION  
**Fecha**: 2026-08-02  
**Autor**: Antigravity AI & B-GUST Engineering  
**Referencia GCC**: Decisión D010 / Timeline C040  
**Hardware Objetivo**: AMD Ryzen 5 8645HS (6 Cores / 12 Threads), NVIDIA RTX 4050 (6GB VRAM), 14GB RAM, NVMe SSD.  

---

## 1. Resumen Ejecutivo y Contexto Hardware

El objetivo central de este plan es adaptar las mejores técnicas de optimización de memoria y cálculo descubiertas en **Unsloth** (`unslothai/unsloth`) y **Colibri** (`JustVugg/colibri`) dentro de nuestro ecosistema modular Rust (`bgustecosystem`).

Dado el hardware local disponible:
- **CPU**: AMD Ryzen 5 8645HS (6 núcleos / 12 hilos de alto rendimiento con soporte AVX2/FMA).
- **GPU**: NVIDIA RTX 4050 con **6GB VRAM** (límite estricto para modelos grandes).
- **RAM**: 14GB memoria del sistema.
- **Almacenamiento**: NVMe SSD de alta velocidad.

Buscamos balancear la memoria **RAM - VRAM - NVMe SSD** para:
1. **Entrenar y Fine-Tunear** modelos de lenguaje (LLMs / SSMs) de 7B-14B parámetros consumiendo menos de 5GB de VRAM mediante técnicas QLoRA optimizadas (inspiradas en Unsloth).
2. **Ejecutar Inferencia** de modelos masivos (MoE / 30B+) en equipos con solo 6GB VRAM y 14GB RAM transmitiendo los expertos dinámicamente desde el NVMe (inspirado en Colibri).

---

## 2. Ingeniería Inversa Profunda

### 2.1. Unsloth (`unslothai/unsloth`)

#### **Mecanismos Core de Rendimiento**:
1. **Manual Backward Pass (Derivación Manual de Gradientes)**:
   - *Problema en PyTorch/HF*: El grafo de autograd guarda todos los tensores intermedios de las activaciones en VRAM durante la pasada hacia adelante (*forward pass*), causando picos de memoria masivos.
   - *Solución Unsloth*: Deriva matemáticamente a mano el gradiente de la función de pérdida con respecto a las matrices de adaptación de rango bajo ($A$ y $B$ de LoRA) y capas de atención. Esto elimina el autograd generativo de PyTorch, ahorrando hasta un 70% de VRAM.
2. **Kernel Fusion (Fusión de Kernels Triton/CUDA)**:
   - Combina múltiples operaciones sucesivas en una sola ejecución GPU:
     - `RoPE` (Rotary Position Embeddings) + `Layernorm` (RMSNorm) + `SwiGLU/GeLU` + `CrossEntropyLoss`.
   - Evita la latencia del "Memory Wall" (lecturas/escrituras repetidas a la VRAM global entre operaciones de tensores).
3. **Optimización QLoRA 4-bit (NF4 + Double Quantization)**:
   - Congela el modelo base en formato **NF4 (NormalFloat 4)** y mantiene en formato FP16/BF16 únicamente los adaptadores LoRA ($A \in \mathbb{R}^{d \times r}, B \in \mathbb{R}^{r \times k}$).
   - Durante la propagación de gradientes, el modelo base de 4 bits nunca cambia ni asigna memoria de gradientes, manteniendo el consumo en VRAM mínimo.
4. **Paged Optimizer States (Offloading Asíncrono de Optimización)**:
   - Offloading no bloqueante de los estados de momentos del optimizador AdamW ($m$ y $v$) hacia la memoria RAM del sistema mientras la GPU procesa el siguiente bloque de capas.

#### **Identificación de Partes Obfuscadas o Cerradas**:
- Unsloth incluye módulos precompilados C++/CUDA y llamados a paquetes propietarios (`unsloth_zoo` / librerías binarias cerradas de aceleración) para proteger su lógica de fusión de kernels.
- **Nuestra Solución en Rust**: No necesitamos su Python/Triton wrapping; podemos escribir funciones nativas en Rust utilizando **`burn`** (o `candle`/kernels CUDA C++ en Rust `sys`) implementando la derivación analítica manual de gradientes para LoRA de manera 100% transparente y gobernada por nuestro código.

---

### 2.2. Colibri (`JustVugg/colibri`)

#### **Mecanismos Core de Rendimiento**:
1. **Disk-Streaming para Modelos MoE (Mixture-of-Experts)**:
   - *Problema tradicional*: Modelos como GLM-5.2 (744B) o Mixtral/DeepSeek requieren cientos de GB de RAM/VRAM para cargarse por completo.
   - *Solución Colibri*: Mantiene en memoria RAM únicamente las capas densas base (embeddings, router de gating y atención global) (~10GB RAM), y realiza un `mmap` (memory mapping) sobre el disco NVMe SSD.
   - Cuando el router selecciona el $Top-K$ de expertos para un token específico, Colibri lee ese bloque cuantizado de 4 bits directamente del archivo en disco bajo demanda, ejecuta la multiplicación matricial en CPU con instrucciones SIMD (AVX2/FMA), y descarta el bloque.
2. **Arquitectura C Pura de Cero Dependencias**:
   - Escrito en C nativo con llamadas directas al sistema de archivos del SO, optimizando la alineación de memoria para aceleración CPU.
3. **Cuantización de Bloques INT4 (I4)**:
   - Reduce el tamaño del modelo en disco de ~1.5TB a ~370GB (o de 30GB a 7GB para modelos de tamaño medio), permitiendo que la velocidad de lectura del NVMe SSD no sature el procesamiento del procesador.

#### **Evaluación de Limitaciones**:
- La velocidad de inferencia por disco es más lenta (0.1 a 2 tokens/segundo) comparada con VRAM pura, pero **permite ejecutar modelos que de otro modo serían imposibles de cargar** en 6GB VRAM / 14GB RAM.

---

## 3. Matriz de Comparación y Estrategia de Adoptar vs. Crear

| Técnica / Algoritmo | Origen | Estado Actual en `bgustecosystem` | Decisión de Arquitectura |
| :--- | :--- | :--- | :--- |
| **Cuantización 4-bit (NF4 / INT4)** | Unsloth / QLoRA | Soportado parcialmente vía safetensors | **ADOPTAR / REFORZAR** en `bgustforge` (soporte nativo de deserialización de bloques cuantizados). |
| **Manual Backward Pass para LoRA** | Unsloth | Inexistente (usaba autograd estándar Burn) | **REPLICAR EN RUST** en `bgusttrainer` (implementar derivación analítica de gradientes de adaptadores $A$ y $B$). |
| **Fused Kernels (RoPE + RMSNorm + SwiGLU)** | Unsloth | Operaciones separadas | **REPLICAR EN RUST** en `bgust-common` / `bgustforge` utilizando simulación de backend SIMD / WGPU. |
| **Disk-Streaming de Expertos MoE (`mmap`)** | Colibri | Inexistente | **REPLICAR EN RUST** en `bgustalgorithms` y `bgustforge` usando la caja `memmap2` y multithreading con `rayon`. |
| **Offloading Asíncrono AdamW (RAM/VRAM)** | Unsloth | Básico | **REPLICAR EN RUST** en `bgusttrainer` mandando estados de momentos a la memoria RAM de CPU. |

### Política de Licencias y Créditos:
- Toda la lógica analítica derivada de Unsloth y Colibri será documentada en [`CREDITS.md`](file:///home/august/code/bgustecosystem/CREDITS.md) reconociendo los conceptos de autoría original bajo sus respectivas licencias abiertas (Apache 2.0 / MIT).
- El código será escrito **100% en Rust nativo y C++ FFI**, manteniendo total gobernanza del código sin dependencias a binarios obfuscados de terceros.

---

## 4. Plan de Implementación por Fases

### **Fase 1: Motor MoE Disk-Streaming & Memory Mapping (`bgustalgorithms` & `bgustforge`)**
- [ ] Implementar el módulo `mmap_expert_streamer.rs` en `bgustforge`/`bgustalgorithms` utilizando la caja `memmap2`.
- [ ] Construir el router de selección de expertos $Top-K$ que carga dinámicamente pesos cuantizados de 4 bits desde el SSD NVMe sin saturar la RAM de 14GB.
- [ ] Optimizar la multiplicación matricial en CPU utilizando `rayon` y vectores acelerados SIMD (AVX2/FMA) para la lectura de expertos.

### **Fase 2: Autograd Manual y Gradientes de Adaptadores LoRA/QLoRA (`bgusttrainer`)**
- [ ] Implementar el módulo `qlora_manual_autograd.rs` en `bgusttrainer`.
- [ ] Escribir la matemática de la regla de la cadena explícita para la actualización de adaptadores de bajo rango:
  $$\Delta W = \frac{\alpha}{r} (B \cdot A)$$
  $$\frac{\partial L}{\partial A} = \frac{\alpha}{r} B^T \cdot \frac{\partial L}{\partial Y}, \quad \frac{\partial L}{\partial B} = \frac{\alpha}{r} \frac{\partial L}{\partial Y} \cdot A^T$$
- [ ] Mantener las matrices base congeladas en 4 bits en VRAM/RAM y actualizar únicamente $A$ y $B$ en VRAM (consumo < 100MB por adaptador).

### **Fase 3: Offloading Asíncrono de Memoria CPU-RAM / VRAM (`bgust-common` & `bgusttrainer`)**
- [ ] Implementar `paged_optimizer.rs` en `bgusttrainer` para almacenar los vectores de momentos de AdamW ($m$ y $v$) en la RAM del sistema (14GB), sincronizándolos de forma asíncrona mediante un buffer circular.
- [ ] Liberar espacio en VRAM durante los ciclos de entrenamiento para permitir secuencias de contexto más largas (hasta 4096 tokens).

### **Fase 4: Integración en CLI, Documentación y Registro GCC (`bgustcli` & `.GCC/index.yaml`)**
- [ ] Exponer comandos de entrenamiento QLoRA y streaming MoE en `bgustcli`.
- [ ] Actualizar [`CREDITS.md`](file:///home/august/code/bgustecosystem/CREDITS.md) atribuyendo las ideas de Unsloth y Colibri.
- [ ] Registrar la decisión D010 en `.GCC/index.yaml`.
- [ ] Validar con `cargo check --workspace` y `cargo test --workspace`.

---

## 5. Equilibrio Recarga de Memoria Triad (RAM / VRAM / NVMe)

```
+-------------------------------------------------------------------+
|                         AMD Ryzen 5 8645HS                        |
|                     (6 Cores / 12 Threads AVX2)                   |
+----------------------------------+--------------------------------+
                                   |
    +------------------------------+------------------------------+
    |                              |                              |
    v                              v                              v
+------------------------+  +------------------------+  +------------------------+
|      NVMe SSD          |  |       RAM (14GB)       |  |     VRAM GPU (6GB)     |
| (Streaming en Disco)   |  | (Memoria Principal)    |  |  (Aceleración Núcleo)  |
+------------------------+  +------------------------+  +------------------------+
| • Pesos cuantizados 4b |  | • KV Cache             |  | • Capas activas        |
| • Expertos MoE (744B)  |  | • Estados AdamW (m,v)  |  | • Adaptadores LoRA A/B |
| • Datasets pesados     |  | • Tokenizer & Buffers  |  | • Matmul de capas      |
+------------------------+  +------------------------+  +------------------------+
```

---

## 6. Próximos Pasos Recomendados

Una vez aprobado este plan, procederemos a la ejecución paso a paso de las fases, garantizando pruebas y commits en GCC y Git por cada módulo desarrollado.
