#!/bin/sh
echo "\"$1\": function (exports, require) {"
cat $1
echo "},"

