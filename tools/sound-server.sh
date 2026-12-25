#!/usr/bin/env bash
# Starts a PipeWire server of its own in XDG_RUNTIME_DIR with a silent speaker and a silent microphone.
# It leaves the real devices alone: no ALSA, no Bluetooth, no camera. Only for a temporary XDG_RUNTIME_DIR.
# Usage: tools/sound-server.sh, prints the process ids to end
set -euo pipefail
if [[ $XDG_RUNTIME_DIR == /run/user/* ]]; then
    echo "This would replace the sound of the desktop session" >&2
    exit 1
fi
config=$XDG_RUNTIME_DIR/sound-config
mkdir -p "$config/pipewire/pipewire.conf.d" "$config/wireplumber/wireplumber.conf.d" "$XDG_RUNTIME_DIR/sound-state"
cat >"$config/pipewire/pipewire.conf.d/silent.conf" <<'END'
context.objects = [
    { factory = adapter
      args = { factory.name = support.null-audio-sink  node.name = silent-speaker  node.description = "Silent speaker"
               media.class = Audio/Sink  object.linger = true  audio.position = [ FL FR ] } }
    { factory = adapter
      args = { factory.name = support.null-audio-sink  node.name = silent-microphone  node.description = "Silent microphone"
               media.class = Audio/Source/Virtual  object.linger = true  audio.position = [ MONO ] } }
]
END
cat >"$config/wireplumber/wireplumber.conf.d/no-devices.conf" <<'END'
wireplumber.profiles = {
    main = {
        hardware.audio = disabled
        hardware.bluetooth = disabled
        hardware.video-capture = disabled
    }
}
END
unset PIPEWIRE_REMOTE
export GIO_USE_VFS=local XDG_CONFIG_HOME=$config XDG_STATE_HOME=$XDG_RUNTIME_DIR/sound-state
pipewire >"$XDG_RUNTIME_DIR/pipewire.log" 2>&1 &
server=$!
for _ in {1..100}; do
    [[ -S $XDG_RUNTIME_DIR/pipewire-0 ]] && break
    sleep 0.05
done
wireplumber >"$XDG_RUNTIME_DIR/wireplumber.log" 2>&1 &
echo "$server $!"
for _ in {1..60}; do
    wpctl inspect @DEFAULT_AUDIO_SINK@ >/dev/null 2>&1 && break
    sleep 0.05
done
