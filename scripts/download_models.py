import os
from huggingface_hub import snapshot_download

models_dir = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', 'models'))
os.makedirs(models_dir, exist_ok=True)

print("Descargando SmolLM2-135M-Instruct (SafeTensors)...")
snapshot_download(repo_id="HuggingFaceTB/SmolLM2-135M-Instruct", local_dir=os.path.join(models_dir, "SmolLM2"), allow_patterns=["*.safetensors", "*.json", "*.txt"])

print("Descargando Qwen2.5-0.5B-Instruct (ONNX Q4)...")
snapshot_download(repo_id="onnx-community/Qwen2.5-0.5B-Instruct", local_dir=os.path.join(models_dir, "Qwen2.5-0.5B"), allow_patterns=["*q4*.onnx", "*.json"])

print("Descargando all-MiniLM-L6-v2 (ONNX)...")
snapshot_download(repo_id="Xenova/all-MiniLM-L6-v2", local_dir=os.path.join(models_dir, "MiniLM-L6"), allow_patterns=["*.onnx", "*.json"])

print("Descargando Table-Transformer (PyTorch/SafeTensors) - Requiere exportación a ONNX...")
snapshot_download(repo_id="microsoft/table-transformer-structure-recognition", local_dir=os.path.join(models_dir, "table-transformer"), allow_patterns=["*.safetensors", "*.json"])

print("Descargando Surya OCR (PyTorch/SafeTensors) - Requiere exportación a ONNX...")
snapshot_download(repo_id="vikp/surya_rec2", local_dir=os.path.join(models_dir, "surya"), allow_patterns=["*.safetensors", "*.json"])

print("Todos los modelos han sido descargados en:", models_dir)
