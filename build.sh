#!/bin/bash

root_path=$(pwd)

src_folds=$(ls -l ${root_path} | awk '/^d/ {print $NF}')

for src_fold in ${src_folds}
do
    pushd ${src_fold} >> /dev/null
    cargo build --verbose
    cargo run
    popd >> /dev/null
done