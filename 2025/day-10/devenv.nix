{ pkgs, ... }:

{
    # Packages available in the shell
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

    # Environment variables (same as your mkShell)
    env.LIBCLANG_PATH = "${pkgs.llvmPackages.libclang.lib}/lib";

    env.BINDGEN_EXTRA_CLANG_ARGS = builtins.concatStringsSep " " [
        "-isystem" "${pkgs.glibc.dev}/include"
        "-isystem" "${pkgs.stdenv.cc.cc}/include"
        "-isystem" "${pkgs.lib.getLib pkgs.clang}/lib/clang/${pkgs.clang.version}/include"
    ];

    env.LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath [
        pkgs.zlib
        pkgs.gfortran.cc.lib
        pkgs.gfortran.cc.libgcc
        pkgs.gmp
    ];

    cachix.enable = false;
}
