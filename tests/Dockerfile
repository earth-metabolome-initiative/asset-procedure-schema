ARG PG_MAJOR=18

FROM postgres:${PG_MAJOR} AS extensions
ARG PG_MAJOR
ARG RUST_TOOLCHAIN=1.99.1
ARG CARGO_PGRX_VERSION=0.20.1
ARG MOLECULAR_FORMULAS_REV=3b038f089caffd457cca37920a4592e767057ca5
ARG UCUMBER_REV=0b8710c2e2e4005123a228d971041b16169f0fb2
RUN apt-get update \
  && apt-get install -y --no-install-recommends \
    "postgresql-server-dev-${PG_MAJOR}" \
    build-essential ca-certificates curl git libclang-dev libicu-dev pkg-config \
  && rm -rf /var/lib/apt/lists/*
ENV CARGO_HOME=/usr/local/cargo RUSTUP_HOME=/usr/local/rustup PATH=/usr/local/cargo/bin:$PATH
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
    | sh -s -- -y --profile minimal --default-toolchain "${RUST_TOOLCHAIN}" \
  && cargo install cargo-pgrx --locked --version "${CARGO_PGRX_VERSION}"
RUN git init /molecular-formulas \
  && git -C /molecular-formulas fetch --depth 1 \
    https://github.com/earth-metabolome-initiative/molecular-formulas "${MOLECULAR_FORMULAS_REV}" \
  && git -C /molecular-formulas checkout FETCH_HEAD \
  && cargo pgrx install --release \
    --manifest-path /molecular-formulas/extensions/postgres/Cargo.toml \
    --no-default-features --features "pg${PG_MAJOR}" \
    --pg-config "/usr/lib/postgresql/${PG_MAJOR}/bin/pg_config"
RUN git init /ucumber \
  && git -C /ucumber fetch --depth 1 https://github.com/LucaCappelletti94/ucumber "${UCUMBER_REV}" \
  && git -C /ucumber checkout FETCH_HEAD \
  && cargo pgrx install --release \
    --manifest-path /ucumber/extensions/postgres/Cargo.toml \
    --no-default-features --features "pg${PG_MAJOR}" \
    --pg-config "/usr/lib/postgresql/${PG_MAJOR}/bin/pg_config"

FROM postgres:${PG_MAJOR}
ARG PG_MAJOR
RUN apt-get update \
  && apt-get install -y --no-install-recommends \
    "postgresql-${PG_MAJOR}-pgtap" \
    "postgresql-${PG_MAJOR}-plpgsql-check" \
    "postgresql-${PG_MAJOR}-postgis-3" \
    libtap-parser-sourcehandler-pgtap-perl \
  && rm -rf /var/lib/apt/lists/*
COPY --from=extensions /usr/lib/postgresql/${PG_MAJOR}/lib/molecular_formulas.so /usr/lib/postgresql/${PG_MAJOR}/lib/
COPY --from=extensions /usr/share/postgresql/${PG_MAJOR}/extension/molecular_formulas* /usr/share/postgresql/${PG_MAJOR}/extension/
COPY --from=extensions /usr/lib/postgresql/${PG_MAJOR}/lib/pg_ucumber.so /usr/lib/postgresql/${PG_MAJOR}/lib/
COPY --from=extensions /usr/share/postgresql/${PG_MAJOR}/extension/pg_ucumber* /usr/share/postgresql/${PG_MAJOR}/extension/
