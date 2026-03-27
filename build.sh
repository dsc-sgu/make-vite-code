#!/bin/sh
mkdir -p dist
{
  cat <<'EOF'
(function () {
  var modules = {
EOF

  cat scripts.txt | xargs -n 1 ./wrap.sh

  cat <<'EOF'
}

var cache = {}

function require(id) {
  if (cache[id]) {
    return cache[id]
  }

  var exports = {}
  cache[id] = exports
  modules[id](exports, require)
  return exports
}

EOF

echo "require(\"$1\")"
echo "})()"
} | terser > dist/bundle.js

