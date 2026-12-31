FROM node:24-bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends git ca-certificates patch
USER node
WORKDIR /home/node
RUN mkdir bluewallet
WORKDIR bluewallet
ARG COMMIT
RUN git init -q && git fetch -q --depth 1 https://github.com/BlueWallet/BlueWallet $COMMIT && git checkout -q FETCH_HEAD
# Older commits need two copies that BlueWallet has deleted. The same commits are in the repositories they were copied from.
RUN git config --global url.https://github.com/gevgasparyan/rn-qr-generator.git.insteadOf ssh://git@github.com/BlueWallet/rn-qr-generator.git
RUN git config --global url.https://github.com/teslamotors/react-native-camera-kit.git.insteadOf ssh://git@github.com/BlueWallet/react-native-camera-kit.git
RUN npm ci
# Jest starts more workers on a computer with more CPUs, and four CPUs already need more than 1g. One worker needs about 1g.
LABEL test="npm run unit -- --maxWorkers=1"
LABEL memory=1500m
