# Licensed under the Apache License, Version 2.0 (the "License");
# you may not use this file except in compliance with the License.
# You may obtain a copy of the License at
#
#     http://www.apache.org/licenses/LICENSE-2.0
#
# Unless required by applicable law or agreed to in writing, software
# distributed under the License is distributed on an "AS IS" BASIS,
# WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
# See the License for the specific language governing permissions and
# limitations under the License.
#
# SPDX-License-Identifier: Apache-2.0

{
  description = "Development environment for the OpenStack client";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    crane.url = "github:ipetkov/crane";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    # Provides `iam-dev`, a single-node IAM to run the client against. Its
    # own inputs are not overridden, so it builds as tested there.
    iam.url = "github:cloud-plane/iam";
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
      rust-overlay,
      crane,
      iam,
    }:
    flake-utils.lib.eachSystem [ "x86_64-linux" "aarch64-linux" "aarch64-darwin" ] (
      system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ (import rust-overlay) ];
        };
        inherit (pkgs) lib;

        # Newer than `rust-version` in Cargo.toml: the locked wasmtime crates
        # of the WASM auth plugins need 1.97.
        rustVersion = "1.97.0";
        rustToolchain = pkgs.rust-bin.stable.${rustVersion}.default.override {
          extensions = [
            "rust-src"
            "rust-analyzer"
            "clippy"
            "rustfmt"
          ];
        };
        craneLib = (crane.mkLib pkgs).overrideToolchain rustToolchain;

        # The passkey plugin talks CTAP2 over USB HID: `fido-hid-rs` runs
        # bindgen and, on Linux, links libudev.
        nativeDeps = with pkgs; [
          pkg-config
          cmake
          clang
        ];
        libraries = [ pkgs.openssl ] ++ lib.optionals pkgs.stdenv.hostPlatform.isLinux [ pkgs.udev ];
        buildEnv = {
          LIBCLANG_PATH = "${pkgs.libclang.lib}/lib";
        };

        rootPath = toString ./.;
        src = lib.cleanSourceWith {
          src = ./.;
          filter =
            path: _type:
            let
              rel = lib.removePrefix "${rootPath}/" (toString path);
            in
            !(
              builtins.elem (baseNameOf path) [
                "target"
                "result"
                ".direnv"
                ".git"
              ]
              || builtins.elem rel [
                ".github"
                "flake.nix"
                "flake.lock"
              ]
            );
          name = "openstack-source";
        };

        # `osc` with the `/v4` auth methods (passkey, federation, JWT) that
        # the IAM of `iam-dev` offers.
        oscArgs = buildEnv // {
          inherit src;
          strictDeps = true;
          pname = "osc";
          version = "0.0.0";
          nativeBuildInputs = nativeDeps;
          buildInputs = libraries;
          cargoExtraArgs = "--locked -p openstack_cli --features keystone_ng,passkey";
          # Tests need a cloud or a terminal.
          doCheck = false;
        };
        osc = craneLib.buildPackage (
          oscArgs
          // {
            cargoArtifacts = craneLib.buildDepsOnly oscArgs;
            meta = {
              description = "OpenStack client rewritten in Rust";
              license = lib.licenses.asl20;
              mainProgram = "osc";
            };
          }
        );

        iam-dev = iam.packages.${system}.iam-dev;
      in
      {
        packages = {
          default = osc;
          inherit osc iam-dev;
        };

        apps = {
          default = flake-utils.lib.mkApp { drv = osc; };
          iam-dev = flake-utils.lib.mkApp { drv = iam-dev; };
        };

        devShells.default = pkgs.mkShell {
          name = "openstack-dev";
          nativeBuildInputs = [ rustToolchain ] ++ nativeDeps;
          buildInputs = libraries;
          packages = [
            iam-dev
            pkgs.cargo-nextest
            # Commit/lint tooling (see .pre-commit-config.yaml)
            pkgs.pre-commit
            pkgs.committed
            pkgs.typos
            pkgs.gitleaks
          ];
          env = buildEnv // {
            RUST_SRC_PATH = "${rustToolchain}/lib/rustlib/src/rust/library";
          };
        };

        formatter = pkgs.nixfmt;
      }
    );
}
