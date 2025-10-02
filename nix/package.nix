{
  lib,
  rustPlatform,
}: let
  fs = lib.fileset;
in
  rustPlatform.buildRustPackage (finalAttrs: {
    pname = "metis";
    version = (builtins.fromTOML (builtins.readFile ../Cargo.toml)).package.version;

    src = fs.toSource {
      root = ../.;
      fileset = fs.unions [
        (fs.fileFilter (file: builtins.any file.hasExt ["rs"]) ../src)
        ../Cargo.lock
        ../Cargo.toml
      ];
    };

    cargoLock.lockFile = "${finalAttrs.src}/Cargo.lock";
    enableParallelBuilding = true;

    meta = {
      description = "A simple rust cli to convert a wireless keyboard pcap capture back into the keyboard inputs.";
      homepage = "https://github.com/DrVoidest/metis";
      mainProgram = "metis";
      license = lib.licenses.mpl20;
      platforms = lib.platforms.linux;
    };
  })
