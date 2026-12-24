#!/bin/bash
# Tambook · macOS installer. Jardim Sonoro, 2026.
set -eu
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PLUGINS="${HOME:?}/Library/Audio/Plug-Ins"
echo "Tambook: asking ninety-six drums to be quiet for a moment…"
put() {
  local name="${1:?}" dest="$PLUGINS/${2:?}"
  if [ -e "$DIR/$name" ]; then
    mkdir -p "$dest"
    rm -rf "${dest:?}/${name:?}"
    cp -R "$DIR/$name" "$dest/"
    xattr -cr "$dest/$name" 2>/dev/null || true
    echo "  -> $dest/$name"
  fi
}
put Tambook.component Components
put Tambook.vst3 VST3
put Tambook.clap CLAP
killall -9 AudioComponentRegistrar 2>/dev/null || true
for other in Components/Tambook.component VST3/Tambook.vst3 CLAP/Tambook.clap; do
  if [ -e "/Library/Audio/Plug-Ins/$other" ]; then
    echo "  !! There is another copy in /Library/Audio/Plug-Ins/$other. Two blocos, one street: remove that one."
  fi
done
echo "Done. Restart your DAW, and warn the neighbours."
