# Auditoría del Ecosistema B-GUST y Propuesta del Microservicio de Enjambre Metacognitivo (`bgustswarm`)

**Estado**: PROPOSED ARCHITECTURE & STRATEGIC AUDIT  
**Fecha**: 2026-08-02  
**Autor**: Antigravity AI & B-GUST Engineering  
**Referencia GCC**: Decisión D011 / Timeline C047  

---

## 1. Auditoría del Ecosistema Actual (`bgustecosystem`)

### **Puntos Fuertes Existentes**:
1. **Núcleo de Infraestructura y ETL Semántico**: `bgustscraper`, `bgustcrawler`, `bgustdown` y `bgustreadimg` proporcionan un pipeline de ingesta offline robusto.
2. **Forja de Algoritmos y Entrenamiento Eficiente**:
   - `bgustalgorithms`: Microservicio independiente con 13 algoritmos puros analíticos (Graph Search, PageRank, HMM, Regresión, Nash, Monte Carlo, MoE Disk-Streaming).
   - `bgusttrainer`: Motor de Deep Learning con QLoRA autograd manual y *paged optimizer* a RAM.
   - `bgustforge`: Traductores isomórficos de embeddings y recetas de destilación.
3. **Orquestación de Grafos**: `bgustflow` ejecuta DAGs orientados a estado con ejecutor `BinaryHeap` de prioridad.

### **Puntos de Mejora e Brechas Identificadas**:
- **Ausencia de una Capa Dedicada de Enjambre y Clonación Cognitiva**: `bgustflow` administra ejecuciones de nodos genéricos (tipo Airflow/LangGraph), pero no posee una abstracción para **modelar la metacognición humana, la autopsia cognitiva, la reflexión crítica y la calibración por sombra (*shadow runs*)**.
- **Interoperabilidad con Estándares de la Industria**: Para lograr que la industria adopte componentes de B-GUST sin abandonar sus herramientas existentes (LangChain, AutoGen, CrewAI, LlamaIndex, MCP - Model Context Protocol), los microservicios deben exponer adaptadores de protocolo **OpenAI-compatible / MCP Servers**.

---

## 2. Estrategia de Compatibilidad con la Industria ("Plug & Play Dentro o Fuera")

El ecosistema B-GUST **no busca competir** con los frameworks populares de la industria, sino ofrecer componentes de infraestructura e inteligencia de ultrabajo consumo que cualquier empresa pueda conectar en sus stacks existentes:

```
+-------------------------------------------------------------------------------+
|                       Herramientas de la Industria                            |
|             (LangChain / AutoGen / CrewAI / LlamaIndex / MCP Clients)         |
+------------------------------------+------------------------------------------+
                                     |
                    Adaptadores REST / gRPC / MCP
                                     |
    +--------------------------------+--------------------------------+
    |                                |                                |
    v                                v                                v
+-----------------------+  +-----------------------+  +-----------------------+
|   bgustalgorithms     |  |      bgustswarm       |  |      bgustforge       |
| (13 Algos Analíticos) |  | (Enjambre Cognitivo)  |  |  (MoE Disk-Streaming) |
+-----------------------+  +-----------------------+  +-----------------------+
```

1. **Servicios Aislados Autónomos**: Cada microservicio (ej. `bgustalgorithms` o `bgustswarm`) puede correr en solitario como un binario de Rust sin requerir la suite entera.
2. **Soporte de MCP (Model Context Protocol)**: Exposición de herramientas B-GUST para agentes externos (ej. Claude Desktop, VS Code Copilot, agentes AutoGen).

---

## 3. Propuesta de Arquitectura: El 10º Microservicio `bgustswarm`

Para integrar la metacognición y el modelado de patrones de pensamiento humanos sin romper la modularidad ni sobrecargar los microservicios existentes, **`bgustswarm`** nace como el microservicio dedicado a la **Orquestación de Enjambres Cognitivos y Clonación Heurística**.

```
bgustswarm/
├── Cargo.toml          # Dependencias (Axum, Utoipa, Tokio, Serde, bgust-common)
└── src/
    ├── main.rs         # Servidor HTTP Axum + Utoipa OpenAPI (/docs en puerto 5006)
    ├── profile.rs      # Esquema de perfil metacognitivo y dimensiones de autopsia
    ├── swarm.rs        # Grafo DAG de enjambre (Analista -> Estratega -> Creador -> Crítico)
    ├── prompt_compiler.rs # Compilador de System Prompts dinámicos con reglas de oro
    └── shadow_runner.rs  # Motor de calibración y análisis de discrepancia
```

---

## 4. Diseño Técnico del Framework Metacognitivo de 4 Fases

`bgustswarm` operacionaliza el proceso metacognitivo en 4 fases técnicas:

```
[ Input del Usuario / Problema ]
               │
               ▼
   ┌──────────────────────┐
   │ Agente 1: Analista   │ ──► Deconstrucción & Triage (Causa raíz vs ruido)
   └──────────────────────┘
               │
               ▼
   ┌──────────────────────┐
   │ Agente 2: Estratega  │ ──► Heurísticas & Análisis por omisión
   └──────────────────────┘
               │
               ▼
   ┌──────────────────────┐
   │ Agente 3: Creador    │ ──► Generación de arquitectura / código / borrador
   └──────────────────────┘
               │
               ▼
   ┌──────────────────────┐
   │ Agente 4: Crítico    │ ──► Filtro de calidad (Reflexión & Bucle de corrección)
   └──────────────────────┘
               │ (¿Puntaje < Umbral?)
               ├──────────────────────┐
               │                      v
               │          [ Parche & Re-intento ]
               ▼
       [ Salida Final ]
```

---

### **Fase 1: Mapeo de la Mente (Perfil Metacognitivo en Rust)**
Definición de la estructura `CognitiveProfile` en `profile.rs`:

```rust
pub struct CognitiveProfile {
    pub id: String,
    pub name: String,
    // 1. Triage & Deconstrucción
    pub triage_filters: Vec<String>,
    pub rejected_patterns: Vec<String>,
    // 2. Hipótesis & Estrategia
    pub reasoning_mode: ReasoningStyle, // Deductivo vs Inductivo
    pub simplicity_bias: f64,           // 0.0 (veloz) a 1.0 (elegancia técnica)
    // 3. Tolerancia al Riesgo
    pub zero_tolerance_lines: Vec<String>,
    pub stopping_condition_threshold: f64,
    // 4. Priorización
    pub priority_precedence: Vec<String>, // ["modularidad", "seguridad", "velocidad"]
    // 5. Sintaxis y Tono
    pub output_density: OutputDensity, // DirectoQuirurgico vs Contextualizado
    pub forbidden_phrases: Vec<String>,
}
```

---

### **Fase 2: Estructurar la Metacognición en un Flujo Agentico (Enjambre DAG)**

El enjambre `MetacognitiveSwarm` ejecuta los 4 agentes especializados:

1. **Agente 1 (Analista - Triage)**: Filtra el ruido, identifica vacíos en la especificación y determina la causa raíz.
2. **Agente 2 (Estratega - Formulación)**: Aplica las reglas de pulgar del usuario y genera la matriz de solución según el orden estricto de precedencia.
3. **Agente 3 (Creador - Generación)**: Escribe la arquitectura, código o respuesta respetando la sintaxis del usuario.
4. **Agente 4 (Crítico - Filtro de Calidad & Reflexión)**: Evalúa la salida del Creador contra las líneas rojas del perfil (`zero_tolerance_lines`). Si detecta violaciones, genera un parche explícito y solicita una re-ejecución al Creador.

---

### **Fase 3: Compilador de System Prompts (`prompt_compiler.rs`)**

`bgustswarm` compila dinámicamente el perfil del usuario en directivas de sistema rígidas para modelos locales (BERT, Mamba, Qwen, SmolLM2):

```text
[SYSTEM PROMPT - AGENTE CRÍTICO]
Persona: Eres el filtro de calidad definitivo del usuario.
Reglas de Oro: Prioriza siempre la modularidad técnica sobre soluciones rápidas.
Líneas Rojas (Prohibiciones Estrictas):
- NUNCA uses bloques try/catch silenciosos.
- NUNCA retornes fallbacks ficticios sin notificar la falla.
Criterio de Parada: El código debe pasar el 100% de las aserciones con un puntaje >= 0.92.
Sintaxis: Explicación quirúrgica en Markdown con diagramas Mermaid cuando aplique.
```

---

### **Fase 4: Bucle de Calibración & Destilación (`shadow_runner.rs`)**

Para refinar el enjambre y lograr que piense exactamente como el usuario:
1. **Ejecución en Sombra (*Shadow Run*)**: Se envían 3-5 tareas reales resueltas por el usuario tanto al enjambre como al historial humano.
2. **Análisis de Discrepancia**: Se calcula el puntaje de similitud coseno de los embeddings latentes (`bgustalgorithms::cosine_similarity`) entre la salida del enjambre y la salida humana.
3. **Parche Automático de Reglas**: Si la salida del enjambre se desvió (ej. fue permisivo o demasiado verboso), el motor genera automáticamente un parche de regla y lo inyecta en el `CognitiveProfile`.

---

## 5. Hoja de Ruta de Implementación de `bgustswarm`

- [ ] **Fase A: Crate & Core Structs**: Crear `/home/august/code/bgustecosystem/bgustswarm` con `CognitiveProfile`, `Analyst`, `Strategist`, `Creator`, `Critic`.
- [ ] **Fase B: Axum REST API & OpenAPI**: Exponer endpoints `/profiles`, `/swarm/run` y `/docs` Swagger UI en el puerto `5006`.
- [ ] **Fase C: Integración en `bgustcli`**: Añadir subcomando `bgustcli swarm --profile <id> --task <json>` y registrar en `bgustcli up`.
- [ ] **Fase D: Integración MCP (Model Context Protocol)**: Permitir que herramientas externas invoquen el enjambre metacognitivo B-GUST.
