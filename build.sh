#!/bin/sh
mkdir -p dist
cat scripts.txt | xargs cat > dist/bundle.js

