# 🎓 Propuesta de Tesis de Maestría y Plan de Seminarios Académicos

**Título de la Tesis Propuesta**: *Metodología Estandarizada de Ingeniería, DevSecOps y Gobernanza para Proyectos de Inteligencia Artificial Enterprise: Un Estudio de Caso Aplicado en B-GUST Forge (AI PaaS)*  
**Autor**: August (Magíster Candidate)  
**Fecha**: 2026-08-03  
**Directorio de Salida**: `docs/thesis_and_academic_seminars_proposal.md`  

---

## 1. 🏛️ Marco Académico y Pilares de Dominio

La maestría y futura línea de investigación doctoral se fundamenta en la integración tridimensional de tres disciplinas maestras:

```
                          ┌───────────────────────────────────────┐
                          │   PILAR 1: PMO, GOBERNANZA & LIDERAZGO│
                          │   ISO 42001, ISO 25010, PMBOK 7,      │
                          │   DevSecOps, QA/QC & Ciclo de Bugs    │
                          └───────────────────┬───────────────────┘
                                              │
                   ┌──────────────────────────┴──────────────────────────┐
                   ▼                                                     ▼
┌───────────────────────────────────────┐             ┌───────────────────────────────────────┐
│ PILAR 2: MLOPS, DATA & MODELOS ML/AI  │             │ PILAR 3: ARQUITECTURA DE SOFTWARE & AI│
│ Data Pipelines, ETLs, Mamba/ISA,      │             │ Control Plane (bgustforge), Swarm     │
│ vLLM Paged, SGLang Radix, QLoRA       │             │ Metacognitivo (bgustswarm), MCP Spec  │
└───────────────────────────────────────┘             └───────────────────────────────────────┘
```

---

## 2. 🔬 Metodología Científica de la Tesis de Maestría

### **Problema de Investigación**
La industria del desarrollo de software carece de un marco metodológico estandarizado que unifique la gestión de proyectos (PMBOK 7), la gobernanza de sistemas de IA (ISO/IEC 42001), el aseguramiento de calidad (QA/QC), el ciclo de vida del error (Bug Lifecycle) y la automatización DevSecOps para sistemas agénticos y de inferencia local.

### **Hipótesis**
Es posible extraer, sistematizar y formalizar un **Manual de Estándares e Ingeniería de Proyectos de IA** a partir del estudio de caso empírico de `bgustforge`, garantizando la reproducibilidad del conocimiento y reduciendo los costos de fallo en proyectos corporativos.

---

## 3. 📚 Plan de Seminarios Académicos (Unidades de Crédito)

Para certificar la suficiencia académica como Magíster y construir la comunidad técnica, se estructuran **4 Seminarios Magistrales**:

### **Seminario I: MLOps Ingestion & Data Pipelines de Alta Concurrencia**
* **Objetivo**: Dominar la ingeniería de datos, web crawling inteligente y preparación de corpus para RAG/MLOps en Rust.
* **Casos de Estudio (`bgustecosystem`)**: `bgustcrawler`, `bgustscraper`, `bgustreadimg` (OCR Sauvola/Surya).
* **Entregable Académico**: Pipeline ETL multi-tenant con deduplicación por filtros Bloom y lineage de datos.

### **Seminario II: Arquitecturas de Inferencia Ultraligera y Espacio de Estados**
* **Objetivo**: Analizar la ingeniería de memoria en inferencia (PagedAttention, RadixAttention) y arquitecturas emergentes (Mamba SSM / ISA vs Transformers).
* **Casos de Estudio (`bgustecosystem`)**: `bgustforge` (PagedKvCache & RadixAttentionTree), `bgusttrainer` (QLoRA manual autograd).
* **Entregable Académico**: Benchmark de eficiencia de memoria KV y aceleración pre-fill 0ms.

### **Seminario III: Orquestación de Enjambres Agénticos y Metacognición Computacional**
* **Objetivo**: Modelar la clonación de heurísticas humanas y la comunicación interoperable mediante Model Context Protocol (MCP).
* **Casos de Estudio (`bgustecosystem`)**: `bgustswarm` (DAG 4-Agentes: Analista → Estratega → Creador → Crítico).
* **Entregable Académico**: Servidor MCP nativo e integración con LangChain, AutoGen y CrewAI.

### **Seminario IV: Gobernanza, DevSecOps y Estandarización de Proyectos de IA**
* **Objetivo**: Formalizar el estándar de calidad ISO/IEC 42001, la gestión de proyectos PMBOK 7 y la auditoría SOC 2 en sistemas de IA local.
* **Casos de Estudio (`bgustecosystem`)**: `bgustui` (TUI), `scripts/install.sh`, `docs/investor/`.
* **Entregable Académico**: Manual de Procedimientos y Estándar DevSecOps para Proyectos de IA Enterprise.

---

## 4. 🧭 Visión Hacia el Doctorado (PhD Roadmap)

La tesis doctoral continuará este trabajo extendiendo la **Teoría de la Metacognición Computacional y la Complejidad Estructural en Sistemas de Agentes Autónomos Self-Healing**, utilizando la instrumentación de `bgustforge` como laboratorio vivo.
