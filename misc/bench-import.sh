#!/bin/sh
# Copyright (c) 2021, 2023 Ali Polatel <alip@exherbo.org>
# SPDX-License-Identifier: GPL-3.0-or-later

root=$(git rev-parse --show-toplevel)
jja="${root}/target/release/jja"
pgn_book="${root}/samples/sample-2.pgn"
tmp_book="/tmp/tmp.bin"

mkdir -p "$root"/target/tmp
tmp="$root"/target/tmp
tmp=$(readlink -f "$tmp")

exec hyperfine \
    --export-json jja-import-hyperfine.json \
    --warmup 5 \
    --prepare "sync; echo 3 | sudo tee /proc/sys/vm/drop_caches; rm -f ${tmp_book}" \
    -L threads 1,2,4,8,16,32,64 \
    -L cachesz 32M,128M,512M,1G \
    -L compfac 1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22 \
    "${jja} import ${pgn_book} -o ${tmp_book} -T{threads} -c{cachesz} --zstd={compfac}"
