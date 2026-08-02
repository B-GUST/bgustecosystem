# Especificación de Integración MCP: `bgustswarm` ↔ `aiyoucli`

**Estado**: PROPOSED INTEGRATION SPECIFICATION  
**Fecha**: 2026-08-02  
**Autor**: Antigravity AI & B-GUST Engineering  
**Referencia GCC**: Decisión D011 / Commit C048  
**Protocolo**: Model Context Protocol (MCP) v1.0 (Stdio & HTTP/SSE Transport)  

---

## 1. Visión General de la Integración

El objetivo de esta integración es permitir que el CLI de agentes **`aiyoucli`** (`~/code/aiyoucli`) consuma el microservicio **`bgustswarm`** como un **Servidor MCP nativo**.

De esta manera, la lógica multi-agente existente en `aiyoucli` (topologías jerárquicas, mallas, routing de tareas) puede inyectar la **metacognición, perfil heurístico de 5 dimensiones y filtro de calidad crítico** de B-GUST sin modificar la arquitectura de `aiyoucli`.

```
+-------------------------------------------------------------------------------+
|                                  aiyoucli                                     |
|               (Multi-Agent Swarm Orchestrator & CLI Tool)                     |
+--------------------------------------+----------------------------------------+
                                       |
                   Model Context Protocol (MCP JSON-RPC)
                                       |
    +----------------------------------+----------------------------------+
    |                                                                     |
    v                                                                     v
+-------------------------------------------------------------------------------+
|                           bgustswarm (MCP Server)                             |
|                                                                               |
|  • Tool 1: bgust_metacognition_profile    (Obtiene perfil de 5 dimensiones)  |
|  • Tool 2: bgust_metacognition_triage     (Filtra ruido e identifica raíz)    |
|  • Tool 3: bgust_metacognition_prompt     (Compila System Prompts rígidos)    |
|  • Tool 4: bgust_metacognition_critic     (Ejecuta reflexión y evaluación)   |
|  • Tool 5: bgust_metacognition_calibrate  (Bucle de sombra & parches LoRA)   |
+-------------------------------------------------------------------------------+
```

---

## 2. Arquitectura del Servidor MCP en `bgustswarm`

`bgustswarm` expondrá un **doble canal de transporte**:

1. **Transporte REST / OpenAPI** (`http://127.0.0.1:5006/v1`): Para ser consumido por microservicios en Rust del ecosistema B-GUST.
2. **Transporte MCP (Model Context Protocol)**:
   - **Modo Stdio**: Invocado como proceso hijo binario (`./target/release/bgustswarm --mcp-stdio`).
   - **Modo SSE/HTTP**: Servidor asíncrono en `http://127.0.0.1:5006/mcp`.

---

## 3. Catálogo de Herramientas MCP Expuestas (`bgustswarm`)

`bgustswarm` registrará los siguientes 5 MCP Tools para `aiyoucli`:

### **Tool 1: `bgust_metacognition_profile`**
- **Descripción**: Retorna las 5 dimensiones del perfil metacognitivo del usuario (Triage, Estrategia, Tolerancia al Riesgo, Priorización y Sintaxis).
- **Parámetros**: `profile_id: Option<String>`
- **Respuesta JSON**:
  ```json
  {
    "profile_id": "august_heuristics",
    "priorities": ["modularidad", "seguridad", "velocidad"],
    "zero_tolerance_lines": ["Prohibido try/catch silencioso", "Prohibido fallbacks vacíos"],
    "output_density": "DirectoQuirurgico"
  }
  ```

### **Tool 2: `bgust_metacognition_triage`**
- **Descripción**: Analiza un problema no estructurado recibido por `aiyoucli`, separando el síntoma ruidoso de la causa raíz e identificando lo que falta en la especificación.
- **Parámetros**: `problem_statement: String`
- **Respuesta JSON**:
  ```json
  {
    "root_cause": "Falta validación de esquemas en el puerto de entrada",
    "noise_discarded": ["Picos de latencia secundarios"],
    "missing_requirements": ["Contrato de tipos para respuesta 422"]
  }
  ```

### **Tool 3: `bgust_metacognition_compile_prompt`**
- **Descripción**: Genera un System Prompt quirúrgico e inyectado con las reglas de oro del usuario para cualquier subagente creado por `aiyoucli` (ej. Analista, Estratega, Creador, Crítico).
- **Parámetros**: `agent_role: String`, `task_context: String`
- **Respuesta JSON**:
  ```json
  {
    "system_prompt": "[SYSTEM PROMPT - ROLE: STRATEGIST]\nReglas de oro: Prioriza la modularidad desacoplada. Prohibido dependencias innecesarias.\nEstrategia: Aplica análisis por omisión sobre la especificación..."
  }
  ```

### **Tool 4: `bgust_metacognition_critic_evaluate`**
- **Descripción**: Aplica el filtro crítico de calidad sobre el código o respuesta generada por los agentes de `aiyoucli`. Si la respuesta viola alguna línea roja, retorna un puntaje de calidad y el parche explícito de corrección.
- **Parámetros**: `input_prompt: String`, `generated_output: String`
- **Respuesta JSON**:
  ```json
  {
    "passed": false,
    "quality_score": 0.78,
    "violations": ["Detectado bloque try/catch silencioso en línea 42"],
    "required_patch": "Reemplazar try/catch por retorno explícito de Result<T, Error>"
  }
  ```

### **Tool 5: `bgust_metacognition_shadow_calibrate`**
- **Descripción**: Ejecuta el bucle de calibración por sombra (*Shadow Run*), comparando la salida de `aiyoucli` con la solución humana de referencia utilizando `bgustalgorithms::cosine_similarity`, y retornando el parche de reglas de prompt o micro-adapter LoRA.
- **Parámetros**: `agent_output: String`, `gold_standard_output: String`

---

## 4. Configuración de Conexión en `aiyoucli`

Para que `aiyoucli` consuma automáticamente `bgustswarm`, basta con agregar la configuración del servidor MCP en el archivo `aiyoucli.config.json` o `.aiyoucli/config.json`:

```json
{
  "mcpServers": {
    "bgustswarm": {
      "command": "/home/august/code/bgustecosystem/target/release/bgustswarm",
      "args": ["--mcp-stdio"],
      "env": {
        "BGUST_COGNITIVE_PROFILE": "august_heuristics",
        "RUST_LOG": "info"
      }
    }
  }
}
```

O en modo servidor de red HTTP/SSE:

```json
{
  "mcpServers": {
    "bgustswarm": {
      "url": "http://127.0.0.1:5006/mcp"
    }
  }
}
```

---

## 5. Flujo de Invocación Paso a Paso (`aiyoucli` + `bgustswarm`)

```
1. Usuario ejecuta en terminal:
   $ aiyoucli agent "Refactoriza la ingesta de datos"

2. aiyoucli consulta el servidor MCP bgustswarm:
   CALL tool: bgust_metacognition_compile_prompt { role: "Analyst" }
   --> bgustswarm retorna System Prompt inyectado con los filtros de triage de August.

3. Agentes de aiyoucli ejecutan la tarea en su enjambre local.

4. aiyoucli valida el resultado final con bgustswarm:
   CALL tool: bgust_metacognition_critic_evaluate { generated_output: "..." }
   --> bgustswarm evalúa contra las líneas rojas (Zero Tolerance).

5. Si pasa la evaluación:
   ✔ aiyoucli entrega el resultado final al usuario.
```

---

## 6. Próximos Pasos de Desarrollador

1. Implementar la caja `rmcp` o `mcp-attr` en `bgustswarm/Cargo.toml` para soportar la especificación oficial MCP v1.0 JSON-RPC.
2. Registrar `bgustswarm` en `bgustcli up` como el 10º microservicio del ecosistema B-GUST.
3. Probar la invocación de MCP Tools directamente desde `aiyoucli doctor` y `aiyoucli mcp list`.
