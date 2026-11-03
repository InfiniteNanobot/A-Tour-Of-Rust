#!/bin/bash

RUST_IMAGE_VERSION_TAG=1.78.0-bookworm
docker container run --rm -it rust:${RUST_IMAGE_VERSION_TAG} rustc --version && cargo --version

for d in 01.hello_world 02.primitives 03.custom_types
do
  echo ""
  echo "===== dir:" $d "====="
  docker container run --rm -v $(pwd):/opt -it rust:${RUST_IMAGE_VERSION_TAG} cargo -V
  docker container run --rm -v $(pwd):/opt -it rust:${RUST_IMAGE_VERSION_TAG} /bin/bash -c "cd /opt/${d} ; cargo run /opt/${d}"
done
