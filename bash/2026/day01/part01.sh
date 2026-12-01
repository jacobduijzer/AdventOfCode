#!/usr/bin/env bash

FILE="${1:?Usage: bash part01.sh FILE}"

awk 'NF { count[$1]++ } END { for (n in count) print count[n], n }' "$FILE" |
  sort -k1,1nr -k2,2n |
  awk 'BEGIN { product = 1 } NR <= 3 { product *= $2 } END { print product }'
