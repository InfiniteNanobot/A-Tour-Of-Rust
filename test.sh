#!/bin/bash

rustc --version && cargo --version
for d in 01.hello_world 02.primitives 03.custom_types
do
  echo ""
  echo "===== dir:" $d "====="
  cd ${d}
  pwd
  cargo test
  cd ../
done
