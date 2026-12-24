FROM node:22-bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends git ca-certificates
USER node
# The project looks for its dependencies in the folder above it. Its instructions leave out assert, events and process.
WORKDIR /home/node
RUN npm install acorn@8.15.0 assert@2.1.0 bip32@1.0.2 bitcoinjs-lib@3.3.2 buffer@6.0.3 crypto-browserify@3.12.1 esbuild@0.25.10 events@3.3.0 process@0.11.10 stream-browserify@3.0.0 && mkdir compass
WORKDIR compass
ARG COMMIT
RUN git init -q && git fetch -q --depth 1 https://github.com/cryobrick/compass $COMMIT && git checkout -q FETCH_HEAD
RUN ./bundle-address.sh
# The comma fix added this check. Remove it, so the test's patch applies before and after the fix.
RUN rm -f check-es2015.js
