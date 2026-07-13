import sys
import os
import pandas as pd

def main():
    if len(sys.argv) < 3:
        print("Usage: python3 convert_to_parquet.py <input_path> <output_path> [mode]")
        sys.exit(1)
        
    input_path = os.path.abspath(sys.argv[1])
    output_path = os.path.abspath(sys.argv[2])
    mode = sys.argv[3].lower() if len(sys.argv) > 3 else "auto"
    
    if not os.path.exists(input_path):
        print(f"Error: Input file not found: {input_path}")
        sys.exit(1)
        
    ext = os.path.splitext(input_path)[1].lower()
    
    # Asegurar que el directorio de salida exista
    os.makedirs(os.path.dirname(output_path), exist_ok=True)
    
    try:
        # Modo automático o tabular directo para CSV/Excel
        if mode == "tabular" or (mode == "auto" and ext in [".csv", ".xlsx", ".xls", ".xlsm", ".ods"]):
            print(f"Leyendo archivo tabular: {input_path}")
            if ext == ".csv":
                df = pd.read_csv(input_path)
            else:
                df = pd.read_excel(input_path)
                
            print(f"Escribiendo {len(df)} filas a Parquet...")
            df.to_parquet(output_path, index=False)
            print(f"Éxito: Guardado en {output_path}")
            
        # Modo texto (para PDF, DOCX, MD, OCR, etc.)
        else:
            print(f"Leyendo archivo de texto: {input_path}")
            with open(input_path, "r", encoding="utf-8") as f:
                content = f.read()
                
            # Separar por párrafos
            paragraphs = [p.strip() for p in content.split("\n\n") if p.strip()]
            
            # Si no hay párrafos grandes, separar por líneas
            if len(paragraphs) <= 1:
                paragraphs = [line.strip() for line in content.split("\n") if line.strip()]
                
            # Si sigue estando vacío
            if not paragraphs:
                paragraphs = [content.strip()]
                
            df = pd.DataFrame({
                "section_index": range(len(paragraphs)),
                "content": paragraphs,
                "source_file": [os.path.basename(input_path)] * len(paragraphs)
            })
            
            print(f"Escribiendo {len(df)} párrafos estructurados a Parquet...")
            df.to_parquet(output_path, index=False)
            print(f"Éxito: Guardado en {output_path}")
            
    except Exception as e:
        print(f"Error durante la conversión a Parquet: {str(e)}")
        sys.exit(1)

if __name__ == "__main__":
    main()
