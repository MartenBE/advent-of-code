{
    inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

    outputs = { self, nixpkgs }:
        let
            system = "x86_64-linux";
            pkgs = import nixpkgs { inherit system; };
        in {
            devShells.${system}.default = pkgs.mkShell {
                packages = with pkgs; [
                    cargo
                    clang
                    cmake
                    gfortran
                    gmp
                    llvmPackages.libclang
                    pkg-config
                    rustc
                    zlib
                ];

                LIBCLANG_PATH = "${pkgs.llvmPackages.libclang.lib}/lib";
                BINDGEN_EXTRA_CLANG_ARGS = builtins.concatStringsSep " " [
                    "-isystem" "${pkgs.glibc.dev}/include"
                    "-isystem" "${pkgs.stdenv.cc.cc}/include"
                    "-isystem" "${pkgs.lib.getLib pkgs.clang}/lib/clang/${pkgs.clang.version}/include"
                ];

                LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath [
                    pkgs.zlib
                    pkgs.gfortran.cc.lib
                    pkgs.gfortran.cc.libgcc
                    pkgs.gmp
                ];
            };
        };
}
