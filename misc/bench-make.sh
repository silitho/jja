#!/bin/bash
# Copyright (c) 2021, 2023 Ali Polatel <alip@exherbo.org>
# SPDX-License-Identifier: GPL-3.0-or-later

root=$(git rev-parse --show-toplevel)
jja="${root}/target/release/jja"
pgn_book="${root}/samples/caissa-ai.pgn"
tmp_book="/tmp/tmp.bin"

mkdir -p "$root"/target/tmp
tmp="$root"/target/tmp
tmp=$(readlink -f "$tmp")

exec hyperfine \
    --export-json jja-make-hyperfine.json \
    --warmup 1 \
    --prepare "sync; echo 3 | sudo tee /proc/sys/vm/drop_caches; rm -f ${tmp_book}" \
    -L threads 1,$(nproc),$(expr $(nproc) '*' 2)  \
    -L compalg bzip2,lz4,lz4hc,snappy,zlib,zstd \
    -L compfac 1,4,7,14,22 \
    -L maxopen 1024,4096 \
    -L batchsz 500,5000,10000 \
    "${jja} make ${pgn_book} -o ${tmp_book} -T{threads} --compression={compalg} --compression-level={compfac} --max-open-files={maxopen} --batch-size={batchsz}"
