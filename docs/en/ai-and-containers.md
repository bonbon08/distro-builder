# AI and containers

[Deutsch](../ki-und-container.md) | **English**

The **Container & KI** (Containers & AI) page of the builder adds local language models and container apps. Both can be packed
into the ISO in advance and then work without internet access.

## Ollama

| Setting | Effect |
|---|---|
| Install Ollama | package `ollama`, service `ollama.service` in the live system and the installed system |
| Acceleration | `cpu` → `ollama`; `cuda` → `+ollama-cuda`; `rocm` → `+ollama-rocm`; `vulkan` → `+ollama-vulkan` |
| Share on the network | `OLLAMA_HOST=0.0.0.0:11434`, otherwise only `127.0.0.1` |
| AI development environment | `python-pytorch` (or `-cuda`/`-rocm` to match the acceleration), `jupyterlab`, `python-numpy`, `python-pandas`, `python-scikit-learn`, `python-huggingface-hub`, `python-pip` |

For CUDA you also need the NVIDIA graphics driver under **Pakete** (Packages). CUDA and ROCm are several GB each.

### Models

You can choose from ready-made models (Llama 3.2/3.1, Qwen 3, Gemma 3, Mistral, DeepSeek R1, Phi-4 mini, nomic-embed-text).
Enter your own models like this:

- from [ollama.com/library](https://ollama.com/library): `qwen2.5-coder:7b`, `llama3.3:70b`
- from other namespaces: `user/model:tag`
- directly from Hugging Face (GGUF): `hf.co/<user>/<repo>:<quantization>`, e.g. `hf.co/bartowski/Llama-3.2-3B-Instruct-GGUF:Q4_K_M`

"Größe prüfen" (Check size) asks the registry for the actual download size and reports unknown names.

**How the models get into the ISO**

1. `distro-builder-core::fetch` downloads the manifest and blobs directly through the registry API (`registry.ollama.ai` or `hf.co`). Ollama does not have to be installed on the build machine.
2. Each blob is checked with SHA256. Interrupted downloads are resumed.
3. The files are stored in Ollama format in `~/DistroBuilder/<id>/cache/ollama/{manifests,blobs}`.
4. They are placed in `airootfs/var/lib/ollama/models` by hard link (or copy).
5. A systemd drop-in sets `OLLAMA_MODELS=/var/lib/ollama/models`. Before starting, it hands directories and manifests to the user `ollama`. The large blobs remain owned by `root` and readable, so that nothing has to be copied to RAM in the live system.

In the live system and after installation:

```bash
ollama list
ollama run llama3.2:3b
```

> Models make the ISO large: at 8–10 GB you need a USB stick of the right size. The models are compressed along with the
> SquashFS, but this saves hardly any space.

## Containers

| Setting | Effect |
|---|---|
| Docker | `docker`, `docker-compose`, `docker-buildx`, `lazydocker`, service `docker.service`; with NVIDIA also `nvidia-container-toolkit` |
| Podman | `podman`, `podman-compose`, `podman-docker`, `distrobox`, `podman.socket` |
| Pack images into the ISO | images from the list and from all Compose stacks are downloaded at build time |

The user is added to the `docker` group automatically.

### Preloaded images

- At build time, Distro Builder downloads each image with **skopeo** (preferred, needs no daemon and no root), otherwise with `docker` or `podman`, as a `docker-archive` to `cache/images/`.
- In the ISO they are stored in `/var/lib/<id>/container-images/*.tar`.
- On the installed system, `<id>-container-import.service` loads them on first boot with `docker load` or `podman load` and then deletes the tar files.
- The images are not imported in the live system (`ConditionKernelCommandLine=!archisobasedir`), because Docker does not run reliably on an overlayfs root.

Short names are completed: `nginx` → `docker.io/library/nginx:latest`.

### Container apps (Compose stacks)

Presets:

| Preset | Address | Note |
|---|---|---|
| Open WebUI | http://localhost:3000 | chat interface for Ollama, `network_mode: host`, uses `http://127.0.0.1:11434` |
| Portainer | https://localhost:9443 | container management |
| SearXNG | http://localhost:8888 | metasearch engine |

Under "Eigener Stack …" (Custom stack) you can add any `compose.yaml`.

In the system:

- `/etc/<id>/compose/<name>/compose.yaml`
- `<id>-compose@<name>.service` (oneshot) runs `docker compose up -d` or `podman-compose up -d`. It is enabled if the "Autostart" switch of the stack is on.
- If a web address is given, there is a menu entry that opens it in the browser.

```bash
systemctl status nebulaos-compose@open-webui
cd /etc/nebulaos/compose/open-webui && sudo docker compose logs -f
```
