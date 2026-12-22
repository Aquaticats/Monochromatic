FROM docker.io/cachyos/cachyos:latest
ARG CACHYOS_IMAGE
FROM ${CACHYOS_IMAGE}
RUN echo fixture
