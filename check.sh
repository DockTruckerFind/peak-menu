#!/bin/sh
set -eu
test -s presets.txt
grep -q . presets.txt
# 8x64-6a3d
