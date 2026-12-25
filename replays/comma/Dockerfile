FROM node:22-bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends git ca-certificates
USER node
# The check looks for acorn in the folder above the project.
WORKDIR /home/node
RUN npm install acorn@8.15.0 && mkdir compass
WORKDIR compass
ARG COMMIT
RUN git init -q && git fetch -q --depth 1 https://github.com/cryobrick/compass $COMMIT && git checkout -q FETCH_HEAD
# The fix added the check. Remove it, so the test's patch applies before and after the fix.
RUN rm -f check-es2015.js
