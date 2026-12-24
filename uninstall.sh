#!/bin/bash
# Tambook · macOS uninstaller. The bloco turns the corner.
set -eu
PLUGINS="${HOME:?}/Library/Audio/Plug-Ins"
rm -rf "${PLUGINS:?}/Components/Tambook.component" \
       "${PLUGINS:?}/VST3/Tambook.vst3" \
       "${PLUGINS:?}/CLAP/Tambook.clap"
killall -9 AudioComponentRegistrar 2>/dev/null || true
echo "If you can still hear them, it is only the street."
