#!/bin/bash

# ==============================================================================
# process_doc.sh - CLI de Procesamiento de Documentos e Imágenes (B-GUST Ecosystem)
# ==============================================================================
# Este CLI integra bgustdown (conversión de documentos) y bgustreadimg (limpieza
# de imágenes/OCR). Soporta modos interactivo (para humanos) y no interactivo/parámetros
# (para agentes de IA o tuberías automatizadas).
# ==============================================================================

# Colores para salida estética y premium
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[0;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
NC='\033[0m' # No Color

# Directorios base del proyecto
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BGUSTDOWN_DIR="$SCRIPT_DIR/bgustdown"
BGUSTREADIMG_DIR="$SCRIPT_DIR/bgustreadimg"
PYTHON_VENV="$SCRIPT_DIR/venv"
CONVERT_PARQUET_PY="$SCRIPT_DIR/convert_to_parquet.py"

# Valores por defecto para ejecución automatizada
INPUT_PATH=""
OUTPUT_DIR=""
FORMAT="md" # md o parquet
INTERACTIVE=true

# Función para mostrar ayuda
show_help() {
    echo -e "${CYAN}Uso:${NC} ./process_doc.sh [opciones]"
    echo ""
    echo -e "${YELLOW}Opciones:${NC}"
    echo "  -i <ruta>      Ruta del archivo de entrada (imagen o documento)."
    echo "  -o <ruta>      Directorio de salida para almacenar los resultados."
    echo "  -f <formato>   Formato de salida esperado: 'md' (Markdown) o 'parquet'. (Por defecto: md)"
    echo "  -h             Muestra esta ayuda."
    echo ""
    echo -e "${YELLOW}Ejemplos:${NC}"
    echo "  Ejecución interactiva:"
    echo "    ./process_doc.sh"
    echo "  Ejecución automatizada (agentes):"
    echo "    ./process_doc.sh -i /ruta/documento.pdf -o /ruta/salida -f md"
    echo "    ./process_doc.sh -i /ruta/factura.jpg -o /ruta/salida -f parquet"
    exit 0
}

# Procesar argumentos de entrada (getopts)
while getopts "i:o:f:h" opt; do
    case "$opt" in
        i) INPUT_PATH="$OPTARG"; INTERACTIVE=false ;;
        o) OUTPUT_DIR="$OPTARG"; INTERACTIVE=false ;;
        f) FORMAT="$OPTARG"; INTERACTIVE=false ;;
        h) show_help ;;
        *) show_help ;;
    esac
done

echo -e "${BLUE}=================================================================${NC}"
echo -e "${CYAN}   🚀 CLI DE PROCESAMIENTO DE DOCUMENTOS - B-GUST ECOSYSTEM   ${NC}"
echo -e "${BLUE}=================================================================${NC}"

# Modo interactivo si faltan parámetros requeridos
if [ "$INTERACTIVE" = true ]; then
    echo -e "${YELLOW}[Modo Interactivo Activo]${NC}"
    
    # 1. Solicitar archivo de entrada
    while true; do
        read -p "📂 Ingrese la ruta de la imagen o documento a procesar: " user_input
        if [ -f "$user_input" ]; then
            INPUT_PATH="$user_input"
            break
        else
            echo -e "${RED}❌ Archivo no encontrado en la ruta: $user_input. Intente de nuevo.${NC}"
        fi
    done

    # 2. Solicitar directorio de almacenamiento
    read -p "💾 Ingrese el directorio donde quiere almacenar los datos obtenidos: " user_output
    if [ -z "$user_output" ]; then
        user_output="./output"
    fi
    OUTPUT_DIR="$user_output"

    # 3. Solicitar formato de salida
    while true; do
        read -p "📝 Ingrese el formato de salida deseado (md/parquet) [md]: " user_format
        if [ -z "$user_format" ]; then
            FORMAT="md"
            break
        elif [ "$user_format" = "md" ] || [ "$user_format" = "parquet" ]; then
            FORMAT="$user_format"
            break
        else
            echo -e "${RED}❌ Formato inválido. Escriba 'md' o 'parquet'.${NC}"
        fi
    done
fi

# Validaciones de Entrada Automática
if [ -z "$INPUT_PATH" ] || [ -z "$OUTPUT_DIR" ]; then
    echo -e "${RED}❌ Error: Faltan argumentos requeridos. Use -h para ayuda.${NC}"
    exit 1
fi

if [ ! -f "$INPUT_PATH" ]; then
    echo -e "${RED}❌ Error: El archivo de entrada no existe: $INPUT_PATH${NC}"
    exit 1
fi

# Normalizar rutas a absolutas
INPUT_PATH="$(cd "$(dirname "$INPUT_PATH")" && pwd)/$(basename "$INPUT_PATH")"
mkdir -p "$OUTPUT_DIR"
OUTPUT_DIR="$(cd "$OUTPUT_DIR" && pwd)"

FILENAME=$(basename -- "$INPUT_PATH")
FILENAME_NO_EXT="${FILENAME%.*}"
EXT="${INPUT_PATH##*.}"
EXT=$(echo "$EXT" | tr '[:upper:]' '[:lower:]')

echo -e "${CYAN}Archivo de Entrada:${NC} $INPUT_PATH"
echo -e "${CYAN}Tipo Detectado:${NC} $EXT"
echo -e "${CYAN}Directorio de Salida:${NC} $OUTPUT_DIR"
echo -e "${CYAN}Formato Solicitado:${NC} $FORMAT"
echo -e "${BLUE}-----------------------------------------------------------------${NC}"

# Verificar dependencias básicas
if ! command -v bun &> /dev/null; then
    echo -e "${RED}❌ Error: 'bun' no está instalado o no se encuentra en el PATH.${NC}"
    exit 1
fi

# Procesar según tipo de archivo
if [[ "$EXT" == "jpg" || "$EXT" == "jpeg" || "$EXT" == "png" || "$EXT" == "bmp" || "$EXT" == "webp" || "$EXT" == "tiff" ]]; then
    # === PIPELINE DE IMAGEN (bgustreadimg + OCR) ===
    echo -e "${YELLOW}⚙️ Procesando imagen con bgustreadimg (Binarización Sauvola)...${NC}"
    
    TEMP_CLEANED_IMG="$OUTPUT_DIR/temp_cleaned_${FILENAME_NO_EXT}.png"
    
    # Ejecutar preprocesamiento adaptativo Sauvola usando bun
    bun "$BGUSTREADIMG_DIR/cli.js" preprocess "$INPUT_PATH" "$TEMP_CLEANED_IMG" 25 0.2 1000
    
    if [ ! -f "$TEMP_CLEANED_IMG" ]; then
        echo -e "${RED}❌ Error: Falló el preprocesamiento de la imagen con bgustreadimg.${NC}"
        exit 1
    fi
    
    echo -e "${YELLOW}⚙️ Ejecutando OCR en la imagen limpia con Tesseract...${NC}"
    
    # Validar tesseract
    if ! command -v tesseract &> /dev/null; then
        echo -e "${RED}❌ Error: 'tesseract' no está instalado. Instálelo para realizar el OCR.${NC}"
        rm -f "$TEMP_CLEANED_IMG"
        exit 1
    fi
    
    # Configurar TESSDATA_PREFIX local si existe eng.traineddata
    TESSDATA_LOCAL="$BGUSTREADIMG_DIR/tessdata"
    if [ -f "$TESSDATA_LOCAL/eng.traineddata" ]; then
        export TESSDATA_PREFIX="$TESSDATA_LOCAL"
        echo -e "${GREEN}✓ Usando base de datos de idioma local (eng.traineddata).${NC}"
    fi
    
    TEMP_TXT_OUT="$OUTPUT_DIR/temp_ocr_${FILENAME_NO_EXT}"
    tesseract "$TEMP_CLEANED_IMG" "$TEMP_TXT_OUT" -l eng --oem 1 --psm 3 &> /dev/null
    
    # Tesseract crea un archivo terminado en .txt
    TEMP_TXT_FILE="${TEMP_TXT_OUT}.txt"
    
    if [ ! -f "$TEMP_TXT_FILE" ]; then
        echo -e "${RED}❌ Error: Falló la ejecución del OCR.${NC}"
        rm -f "$TEMP_CLEANED_IMG"
        exit 1
    fi
    
    # Mapear salida final
    if [ "$FORMAT" = "md" ]; then
        FINAL_OUT="$OUTPUT_DIR/${FILENAME_NO_EXT}.md"
        # Agregar cabecera Markdown
        echo -e "# OCR Result: ${FILENAME}\n\n$(cat "$TEMP_TXT_FILE")" > "$FINAL_OUT"
        echo -e "${GREEN}✓ Documento Markdown guardado correctamente en:${NC} $FINAL_OUT"
    else
        FINAL_OUT="$OUTPUT_DIR/${FILENAME_NO_EXT}.parquet"
        # Usar script Python para convertir el texto plano a Parquet
        "$PYTHON_VENV/bin/python" "$CONVERT_PARQUET_PY" "$TEMP_TXT_FILE" "$FINAL_OUT" "text"
        echo -e "${GREEN}✓ Conjunto de datos Parquet guardado correctamente en:${NC} $FINAL_OUT"
    fi
    
    # Limpieza de archivos temporales de imagen
    rm -f "$TEMP_CLEANED_IMG"
    rm -f "$TEMP_TXT_FILE"
    
else
    # === PIPELINE DE DOCUMENTO (bgustdown) ===
    echo -e "${YELLOW}⚙️ Convirtiendo documento con bgustdown...${NC}"
    
    TEMP_MD_OUT="$OUTPUT_DIR/temp_${FILENAME_NO_EXT}.md"
    
    # Ejecutar conversión estructurada usando bun
    bun "$BGUSTDOWN_DIR/cli.js" convert "$INPUT_PATH" > "$TEMP_MD_OUT"
    
    if [ ! -f "$TEMP_MD_OUT" ] || [ ! -s "$TEMP_MD_OUT" ]; then
        echo -e "${RED}❌ Error: Falló la conversión del documento con bgustdown.${NC}"
        rm -f "$TEMP_MD_OUT"
        exit 1
    fi
    
    # Mapear salida final
    if [ "$FORMAT" = "md" ]; then
        FINAL_OUT="$OUTPUT_DIR/${FILENAME_NO_EXT}.md"
        mv "$TEMP_MD_OUT" "$FINAL_OUT"
        echo -e "${GREEN}✓ Documento Markdown guardado correctamente en:${NC} $FINAL_OUT"
    else
        FINAL_OUT="$OUTPUT_DIR/${FILENAME_NO_EXT}.parquet"
        # Decidir si la conversión es tabular o texto estructurado
        if [[ "$EXT" == "csv" || "$EXT" == "xlsx" || "$EXT" == "xls" || "$EXT" == "xlsm" || "$EXT" == "ods" ]]; then
            # Si es tabular (Excel/CSV), convertimos directamente desde el original para preservar estructura de base de datos
            "$PYTHON_VENV/bin/python" "$CONVERT_PARQUET_PY" "$INPUT_PATH" "$FINAL_OUT" "tabular"
        else
            # Si es PDF/DOCX, convertimos el Markdown estructurado obtenido por bgustdown
            "$PYTHON_VENV/bin/python" "$CONVERT_PARQUET_PY" "$TEMP_MD_OUT" "$FINAL_OUT" "text"
        fi
        rm -f "$TEMP_MD_OUT"
        echo -e "${GREEN}✓ Conjunto de datos Parquet guardado correctamente en:${NC} $FINAL_OUT"
    fi
fi

echo -e "${BLUE}=================================================================${NC}"
echo -e "${GREEN}🎉 PROCESAMIENTO COMPLETADO EXITOSAMENTE!${NC}"
echo -e "${BLUE}=================================================================${NC}"
exit 0
