#!/usr/bin/env bash
# 🚀 BGUST Ecosystem Monitor & Orchestrator

# Configuración de colores
GREEN='\033[0;32m'
CYAN='\033[0;36m'
BLUE='\033[0;34m'
PURPLE='\033[0;35m'
RED='\033[0;31m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

LOG_DIR="logs"
PID_FILE=".bgust-pids"

print_banner() {
    clear
    echo -e "${PURPLE}"
    echo "    __                     __                                                  __             "
    echo "   / /_   ____ _ __  __   / /_  ___  _____ ____   _____ __  __  _____  / /_  ___   ____ ___  "
    echo "  / __ \ / __ \`/ / / /   / __ \/ _ \/ ___// __ \ / ___// / / / / ___/ / __// _ \ / __ \`__ \ "
    echo " / /_/ // /_/ / /_/ /   / /_/ /  __/ /__ / /_/ /(__  )/ /_/ / (__  ) / /_ /  __// / / / / / "
    echo "/_.___/ \__, /\__,_/   /_.___/\___/\___/ \____//____/ \__, / /____/  \__/ \___//_/ /_/ /_/  "
    echo "       /____/                                        /____/                                 "
    echo -e "${CYAN}--- Monitor y Orquestador del Ecosistema de IA local (v0.1.0) ---${NC}\n"
}

check_prereqs() {
    echo -e "${BLUE}[+] Comprobando prerrequisitos del sistema...${NC}"
    
    # Comprobar Cargo (Rust)
    if ! command -v cargo &> /dev/null; then
        echo -e "${RED}[❌] Error: Rust/Cargo no está instalado. Instálalo en https://rustup.rs/${NC}"
        exit 1
    fi
    echo -e "${GREEN}[✔] Rust/Cargo detectado.${NC}"

    # Comprobar Node/NPM
    if ! command -v npm &> /dev/null; then
        echo -e "${RED}[❌] Error: Node.js/NPM no está instalado.${NC}"
        exit 1
    fi
    echo -e "${GREEN}[✔] Node.js/NPM detectado.${NC}"

    # Comprobar Docker
    if ! command -v docker &> /dev/null; then
        echo -e "${RED}[❌] Error: Docker no está instalado.${NC}"
        exit 1
    fi
    echo -e "${GREEN}[✔] Docker detectado.${NC}"
}

install_scraper_deps() {
    if [ ! -d "bgustscraper/worker/node_modules" ]; then
        echo -e "${YELLOW}[!] Dependencias del worker de bgustscraper no encontradas. Instalando...${NC}"
        cd bgustscraper/worker || exit
        npm install
        npx playwright install chromium
        cd ../..
        echo -e "${GREEN}[✔] Dependencias instaladas correctamente.${NC}"
    else
        echo -e "${GREEN}[✔] Dependencias del worker de bgustscraper ya están instaladas.${NC}"
    fi
}

build_workspace() {
    echo -e "${BLUE}[+] Verificando compilación del espacio de trabajo...${NC}"
    # Si algún binario no existe en debug, compilamos
    if [ ! -f "target/debug/bgustscraper" ] || [ ! -f "target/debug/bgustcrawler" ] || \
       [ ! -f "target/debug/bgustengineer" ] || [ ! -f "target/debug/bgusttrainer" ] || \
       [ ! -f "target/debug/bgustflow" ] || [ ! -f "target/debug/bgustsimulator" ] || \
       [ ! -f "target/debug/bgustserver" ] || [ ! -f "target/debug/bgustforge" ]; then
        echo -e "${YELLOW}[!] Faltan binarios compilados en el workspace. Compilando en modo Debug...${NC}"
        cargo build --workspace
        if [ $? -ne 0 ]; then
            echo -e "${RED}[❌] Error: La compilación del workspace falló.${NC}"
            exit 1
        fi
        echo -e "${GREEN}[✔] Compilación del workspace completada.${NC}"
    else
        echo -e "${GREEN}[✔] Binarios del workspace ya compilados y listos.${NC}"
    fi
}

start_infra() {
    echo -e "${BLUE}[+] Asegurando contenedores de infraestructura Docker...${NC}"
    docker-compose up -d
    echo -e "${GREEN}[✔] Infraestructura (Redpanda, SurrealDB, MinIO, MLflow) iniciada en segundo plano.${NC}"
    echo -e "${YELLOW}[!] Esperando 5 segundos a que los servicios estén listos...${NC}"
    sleep 5
}

start_daemons() {
    mkdir -p "$LOG_DIR"
    echo -e "${BLUE}[+] Lanzando microservicios del ecosistema en segundo plano...${NC}"

    # Detener previamente si existen
    stop_daemons silent

    # 1. bgustcrawler
    nohup ./target/debug/bgustcrawler > "$LOG_DIR/bgustcrawler.log" 2>&1 &
    PID_CRAWLER=$!
    echo "$PID_CRAWLER" >> "$PID_FILE"
    echo -e "${GREEN}[✔] bgustcrawler daemon iniciado (PID: $PID_CRAWLER)${NC}"

    # 2. bgustengineer
    nohup ./target/debug/bgustengineer > "$LOG_DIR/bgustengineer.log" 2>&1 &
    PID_ENGINEER=$!
    echo "$PID_ENGINEER" >> "$PID_FILE"
    echo -e "${GREEN}[✔] bgustengineer daemon iniciado (PID: $PID_ENGINEER)${NC}"

    # 3. bgusttrainer
    nohup ./target/debug/bgustrainer > "$LOG_DIR/bgusttrainer.log" 2>&1 &
    PID_TRAINER=$!
    echo "$PID_TRAINER" >> "$PID_FILE"
    echo -e "${GREEN}[✔] bgusttrainer daemon iniciado (PID: $PID_TRAINER)${NC}"

    # 4. bgustsimulator
    nohup ./target/debug/bgustsimulator > "$LOG_DIR/bgustsimulator.log" 2>&1 &
    PID_SIMULATOR=$!
    echo "$PID_SIMULATOR" >> "$PID_FILE"
    echo -e "${GREEN}[✔] bgustsimulator daemon iniciado (PID: $PID_SIMULATOR)${NC}"

    # 5. bgustserver
    nohup ./target/debug/bgustserver > "$LOG_DIR/bgustserver.log" 2>&1 &
    PID_SERVER=$!
    echo "$PID_SERVER" >> "$PID_FILE"
    echo -e "${GREEN}[✔] bgustserver API Gateway iniciado (PID: $PID_SERVER)${NC}"

    # 6. bgustforge
    nohup ./target/debug/bgustforge > "$LOG_DIR/bgustforge.log" 2>&1 &
    PID_FORGE=$!
    echo "$PID_FORGE" >> "$PID_FILE"
    echo -e "${GREEN}[✔] bgustforge Orchestrator/Gateway iniciado (PID: $PID_FORGE)${NC}"
    
    echo -e "${YELLOW}[!] Todos los demonios se están ejecutando. Logs guardados en la carpeta '$LOG_DIR/'.${NC}"
}

stop_daemons() {
    if [ -f "$PID_FILE" ]; then
        if [ "$1" != "silent" ]; then
            echo -e "${BLUE}[-] Deteniendo microservicios locales en segundo plano...${NC}"
        fi
        while read -r pid; do
            if kill -0 "$pid" &>/dev/null; then
                kill "$pid"
            fi
        done < "$PID_FILE"
        rm -f "$PID_FILE"
        if [ "$1" != "silent" ]; then
            echo -e "${GREEN}[✔] Demonios detenidos correctamente.${NC}"
        fi
    fi
}

check_status() {
    print_banner
    echo -e "${CYAN}================= ESTADO DEL ECOSISTEMA =================${NC}"
    
    echo -e "\n${BLUE}[1] Contenedores Docker:${NC}"
    docker ps --format "table {{.Names}}\t{{.Status}}\t{{.Ports}}" | grep bgust
    
    echo -e "\n${BLUE}[2] Demonios locales en segundo plano:${NC}"
    if [ -f "$PID_FILE" ]; then
        # Check crawler
        read -r pid_c < <(head -n 1 "$PID_FILE")
        if kill -0 "$pid_c" &>/dev/null; then
            echo -e "${GREEN}● bgustcrawler (PID: $pid_c) -> RUNNING${NC}"
        else
            echo -e "${RED}○ bgustcrawler (PID: $pid_c) -> STOPPED${NC}"
        fi

        # Check engineer
        read -r pid_e < <(tail -n +2 "$PID_FILE" | head -n 1)
        if kill -0 "$pid_e" &>/dev/null; then
            echo -e "${GREEN}● bgustengineer (PID: $pid_e) -> RUNNING${NC}"
        else
            echo -e "${RED}○ bgustengineer (PID: $pid_e) -> STOPPED${NC}"
        fi

        # Check trainer
        read -r pid_t < <(tail -n +3 "$PID_FILE" | head -n 1)
        if kill -0 "$pid_t" &>/dev/null; then
            echo -e "${GREEN}● bgusttrainer (PID: $pid_t) -> RUNNING${NC}"
        else
            echo -e "${RED}○ bgusttrainer (PID: $pid_t) -> STOPPED${NC}"
        fi

        # Check simulator
        read -r pid_s < <(tail -n +4 "$PID_FILE" | head -n 1)
        if kill -0 "$pid_s" &>/dev/null; then
            echo -e "${GREEN}● bgustsimulator (PID: $pid_s) -> RUNNING${NC}"
        else
            echo -e "${RED}○ bgustsimulator (PID: $pid_s) -> STOPPED${NC}"
        fi

        # Check server
        read -r pid_srv < <(tail -n +5 "$PID_FILE" | head -n 1)
        if [ -n "$pid_srv" ] && kill -0 "$pid_srv" &>/dev/null; then
            echo -e "${GREEN}● bgustserver (PID: $pid_srv) -> RUNNING${NC}"
        else
            echo -e "${RED}○ bgustserver (PID: $pid_srv) -> STOPPED${NC}"
        fi

        # Check forge
        read -r pid_f < <(tail -n +6 "$PID_FILE" | head -n 1)
        if [ -n "$pid_f" ] && kill -0 "$pid_f" &>/dev/null; then
            echo -e "${GREEN}● bgustforge (PID: $pid_f) -> RUNNING${NC}"
        else
            echo -e "${RED}○ bgustforge (PID: $pid_f) -> STOPPED${NC}"
        fi
    else
        echo -e "${YELLOW}No hay demonios locales iniciados por este monitor.${NC}"
    fi
    echo -e "${CYAN}=========================================================${NC}"
}

trigger_crawl() {
    echo -e "\n${BLUE}[+] Disparando ingesta automatizada mediante Kafka...${NC}"
    read -p "Introduce la URL semilla a descargar: " crawl_url
    if [ -z "$crawl_url" ]; then
        echo -e "${RED}URL inválida. Cancelando.${NC}"
        return
    fi

    # Generar JSON payload
    payload="{\"url\":\"$crawl_url\",\"client_id\":\"bugust\",\"project_id\":\"bertlegal\",\"domain\":\"legal\",\"deep_scan\":false}"
    
    # Enviar mensaje a Redpanda usando rpk dentro del contenedor Docker
    echo "$payload" | docker exec -i bgust-redpanda rpk topic produce crawl_tasks &>/dev/null
    
    echo -e "${GREEN}[✔] Mensaje publicado en el topic 'crawl_tasks'.${NC}"
    echo -e "${YELLOW}[!] bgustcrawler procesará la descarga y la enviará a bgustengineer para la limpieza ETL con Polars.${NC}"
}

# --- Bucle Principal del Menú ---
check_prereqs
install_scraper_deps
build_workspace
start_infra
start_daemons

while true; do
    echo -e "\n${BLUE}Selecciona una opción del monitor:${NC}"
    echo -e "1. ${GREEN}Ver Estado del Ecosistema${NC}"
    echo -e "2. ${GREEN}Ejecutar Ingesta Interactiva (bgustscraper)${NC}"
    echo -e "3. ${GREEN}Disparar Ingesta Automatizada por Cola (Kafka/Crawler)${NC}"
    echo -e "4. ${GREEN}Ejecutar Flujo de Automatización YAML (bgustflow)${NC}"
    echo -e "5. ${GREEN}Ver Logs de los Servicios${NC}"
    echo -e "6. ${RED}Detener Demonios Locales${NC}"
    echo -e "7. ${YELLOW}Salir${NC}"
    read -p "Opción: " opt

    case $opt in
        1)
            check_status
            ;;
        2)
            echo -e "\n${CYAN}Lanzando CLI de Ingesta Interactiva...${NC}"
            ./target/debug/bgustscraper
            ;;
        3)
            trigger_crawl
            ;;
        4)
            echo -e "\n${CYAN}Ejecutando motor de flujos YAML local (bgustflow)...${NC}"
            ./target/debug/bgustflow
            ;;
        5)
            echo -e "\n${CYAN}Mostrando logs activos. Pulsa Ctrl+C para salir.${NC}"
            tail -n 20 -f "$LOG_DIR"/*.log
            ;;
        6)
            stop_daemons
            ;;
        7)
            echo -e "\n${YELLOW}Saliendo...${NC}"
            stop_daemons silent
            exit 0
            ;;
        *)
            echo -e "${RED}Opción inválida.${NC}"
            ;;
    esac
done
