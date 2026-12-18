# Engine sidecars

Tauri `externalBin` expects platform-specific binaries here:

```text
stillk-engine-<rust-target-triple>[.exe]
```

Build them with:

```bash
./scripts/build-engine-sidecar.sh
# or a thin local shim for `tauri dev`:
./scripts/build-engine-sidecar.sh --dev-shim
```
