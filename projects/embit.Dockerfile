FROM python:3.13-slim-bookworm
RUN apt-get update && apt-get install -y --no-install-recommends git ca-certificates && pip install pytest==8.4.2 pytest-cov==7.0.0 && useradd -m dev
USER dev
WORKDIR /home/dev
RUN mkdir embit
WORKDIR embit
ENV PYTHONPATH=src
LABEL test="pytest -q tests/tests"
ARG COMMIT
RUN git init -q && git fetch -q --depth 1 https://github.com/diybitcoinhardware/embit $COMMIT && git checkout -q FETCH_HEAD
