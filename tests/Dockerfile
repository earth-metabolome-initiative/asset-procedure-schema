ARG POSTGRES_IMAGE=postgres:18.7@sha256:5bf055c7e002b432aea71501b03b09c53097f68e4456a87529efb48637fae579

FROM ${POSTGRES_IMAGE} AS extensions
ARG RUST_TOOLCHAIN=1.99.1
ARG CARGO_PGRX_VERSION=0.20.1
# The commit of the `v0.2.0` tag, whose `pg_ucumber` is the version `0.1.0` the migrations create.
ARG UCUMBER_COMMIT=903fb38f0c3e1f44d9bd78e012731fc796f806f5
# The commit whose `molecular_formulas` is the version `0.4.0` the migrations create.
ARG MOLECULAR_FORMULAS_COMMIT=43bedcb345b1b04ec5cc1be34a4a6fbea34c14c1
RUN apt-get update \
  && apt-get install -y --no-install-recommends \
    "postgresql-server-dev-18=${PG_VERSION}" \
    build-essential ca-certificates curl git libclang-dev libicu-dev pkg-config \
  && rm -rf /var/lib/apt/lists/*
ENV CARGO_HOME=/usr/local/cargo RUSTUP_HOME=/usr/local/rustup PATH=/usr/local/cargo/bin:$PATH
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
    | sh -s -- -y --profile minimal --default-toolchain "${RUST_TOOLCHAIN}" \
  && cargo install cargo-pgrx --locked --version "${CARGO_PGRX_VERSION}"
RUN git init /ucumber \
  && git -C /ucumber fetch --depth 1 https://github.com/LucaCappelletti94/ucumber "${UCUMBER_COMMIT}" \
  && git -C /ucumber checkout FETCH_HEAD \
  && cargo pgrx install --release \
    --manifest-path /ucumber/extensions/postgres/Cargo.toml \
    --no-default-features --features pg18 \
    --pg-config /usr/lib/postgresql/18/bin/pg_config
RUN git init /molecular-formulas \
  && git -C /molecular-formulas fetch --depth 1 https://github.com/earth-metabolome-initiative/molecular-formulas "${MOLECULAR_FORMULAS_COMMIT}" \
  && git -C /molecular-formulas checkout FETCH_HEAD \
  && cargo pgrx install --release \
    --manifest-path /molecular-formulas/extensions/postgres/Cargo.toml \
    --no-default-features --features pg18 \
    --pg-config /usr/lib/postgresql/18/bin/pg_config

FROM ${POSTGRES_IMAGE}
# The archive keeps every package version the main repository has dropped.
RUN echo "deb [ signed-by=/usr/local/share/keyrings/postgres.gpg.asc ] http://apt-archive.postgresql.org/pub/repos/apt trixie-pgdg-archive main" \
    > /etc/apt/sources.list.d/pgdg-archive.list \
  && apt-get update \
  && apt-get install -y --no-install-recommends \
    postgresql-18-postgis-3=3.7.0+dfsg-3.pgdg13+1 \
    postgresql-18-postgis-3-scripts=3.7.0+dfsg-3.pgdg13+1 \
    postgresql-18-pgtap=1.3.4-2.pgdg13+1 \
    postgresql-18-plpgsql-check=2.12.1-1.pgdg13+1 \
    libtap-parser-sourcehandler-pgtap-perl=3.37-1.pgdg130+1 \
  && rm -rf /var/lib/apt/lists/*
COPY --from=extensions /usr/lib/postgresql/18/lib/pg_ucumber.so /usr/lib/postgresql/18/lib/
COPY --from=extensions /usr/share/postgresql/18/extension/pg_ucumber* /usr/share/postgresql/18/extension/
COPY --from=extensions /usr/lib/postgresql/18/lib/molecular_formulas.so /usr/lib/postgresql/18/lib/
COPY --from=extensions /usr/share/postgresql/18/extension/molecular_formulas* /usr/share/postgresql/18/extension/
