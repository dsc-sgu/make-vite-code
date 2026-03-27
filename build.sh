#!/bin/sh
mkdir -p dist
cat scripts.txt | xargs cat | terser > dist/bundle.js

