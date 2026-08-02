# Consolidación de Algoritmos y Optimización de Inferencia/Entrenamiento

Este capítulo documenta las actualizaciones arquitectónicas más recientes en **`bgustecosystem`**, enfocadas en la consolidación de microservicios y la integración de técnicas avanzadas de optimización de hardware inspiradas en **Unsloth** y **Colibri**.

---

## 1. Separación por Capas y Consolidación (`bgustalgorithms`)

Para mantener un diseño hexagonal estricto y un código modular por capas:
- **`bgustalgorithms`**: Microservicio dedicado que aloja **13 algoritmos puros y analíticos no-neuronales** (BFS, DFS, Greedy Search, Priority Queue, PageRank, HMM Viterbi, Regresión Lineal, Regresión Logística, Similitud de Coseno, Sentimiento por Lexicón, Equilibrio de Nash, Simulación Monte Carlo y MoE Expert Disk-Streaming).
- **`bgusttrainer`**: Aislado exclusivamente para modelos pesados y arquitecturas de **Deep Learning** (BERT, Mamba, ISA, DQN).
- **`bgustsimulator`**: Servicio de diagnóstico que consume `bgustalgorithms` mediante API/REST.

---

## 2. Inferencia y Entrenamiento Eficiente (Unsloth & Colibri)

### **Derivación Manual de Gradientes (Unsloth)**
- En lugar de depender de autograd generativo de grafos pesados, `bgusttrainer::qlora_manual_autograd` deriva matemáticamente a mano los gradientes analíticos para los adaptadores de bajo rango $A$ y $B$ de LoRA.
- Mantiene congelado el modelo base en 4 bits (NF4), logrando entrenamientos locales con menos de **100MB de overhead de VRAM**.

### **Paged Optimizer (Offloading a RAM)**
- Los vectores de momentos de AdamW ($m$ y $v$) se almacenan de forma asíncrona en la memoria RAM del sistema (14GB), liberando espacio crítico en los 6GB de VRAM de la GPU para procesar secuencias de contexto más largas.

### **MoE Disk-Streaming (Colibri)**
- Implementado en `bgustalgorithms::moe_expert_streamer`: realiza un mapeo en memoria (`mmap2`) del archivo de pesos en el disco NVMe SSD.
- El router Softmax selecciona el $Top-K$ de expertos y realiza la multiplicación matricial en paralelo utilizando la CPU AMD Ryzen 5 8645HS acelerada con instrucciones SIMD vía `rayon`.

---

## 3. Integración en CLI (`bgustcli`)

El CLI del ecosistema ofrece comandos nativos para ejecutar estas capacidades:

```bash
# Iniciar infraestructura
bgustcli up

# Ejecutar paso de entrenamiento QLoRA local
bgustcli qlora --rank 2 --alpha 16.0 --lr 0.05

# Inferencia por disk-streaming MoE
bgustcli moe-stream --experts 8 --top-k 2

# Ejecutar demo E2E completa
bgustcli e2e
```
