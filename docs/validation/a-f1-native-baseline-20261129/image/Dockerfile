FROM node:24.18.0-bookworm@sha256:5711a0d445a1af54af9589066c646df387d1831a608226f4cd694fc59e745059
RUN apt-get update && apt-get install --yes --no-install-recommends build-essential pkg-config libayatana-appindicator3-dev librsvg2-dev libssl-dev libwebkit2gtk-4.1-dev && rm -rf /var/lib/apt/lists/*
WORKDIR /source
USER node
