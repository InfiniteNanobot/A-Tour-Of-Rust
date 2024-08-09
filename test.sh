#!/bin/bash

rustc --version && cargo --version
for d in hello_world primitives custom_types
do
  echo ""
  echo "===== dir:" $d "====="
  cd ${d}
  pwd
  cargo test
  cd ../
done
