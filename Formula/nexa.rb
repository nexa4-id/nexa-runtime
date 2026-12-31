class Nexa < Formula
  desc "Experimental programming language runtime with parallel workers"
  homepage "https://github.com/nexa4-id/nexa-runtime"
  version "0.24.0-alpha.1"
  license "MIT"

  on_macos do
    depends_on arch: :arm64
    url "https://github.com/nexa4-id/nexa-runtime/releases/download/v0.24.0-alpha.1/nexa-v0.24.0-alpha.1-macos-arm64.zip"
    sha256 "72b0342c595ebbf2b840d8ad2f5d796ef899cfb1350ffab63e0696164247d814"
  end

  on_linux do
    if Hardware::CPU.arm?
      url "https://github.com/nexa4-id/nexa-runtime/releases/download/v0.24.0-alpha.1/nexa-v0.24.0-alpha.1-linux-arm64.zip"
      sha256 "410eaa86e682b65b7ed7eda82c351604deb0ba8b3d1217b3d9941b861cd79ef9"
    else
      url "https://github.com/nexa4-id/nexa-runtime/releases/download/v0.24.0-alpha.1/nexa-v0.24.0-alpha.1-linux-x64.zip"
      sha256 "35869622b1273c7a644092b0cf69df5f415fa920b650103c91e770fc1a220cf6"
    end
  end

  def install
    chmod 0755, "nexa"
    bin.install "nexa"
    pkgshare.install "examples", "compiler"
  end

  test do
    (testpath/"hello.nx").write "fn main() { print(6 * 7); }"
    assert_equal "42", shell_output("#{bin}/nexa run hello.nx").strip
  end
end
