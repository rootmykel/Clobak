class Clobak < Formula
  desc "Lightweight, local-first terminal coding assistant - sign in with OpenRouter"
  homepage "https://github.com/rootmykel/clobak"
  version "0.1.0"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/rootmykel/clobak/releases/download/v0.1.0/clobak-aarch64-apple-darwin.tar.gz"
      sha256 "REPLACE_WITH_REAL_SHA256_AFTER_RELEASE"
    end
    on_intel do
      url "https://github.com/rootmykel/clobak/releases/download/v0.1.0/clobak-x86_64-apple-darwin.tar.gz"
      sha256 "REPLACE_WITH_REAL_SHA256_AFTER_RELEASE"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/rootmykel/clobak/releases/download/v0.1.0/clobak-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "REPLACE_WITH_REAL_SHA256_AFTER_RELEASE"
    end
    on_intel do
      url "https://github.com/rootmykel/clobak/releases/download/v0.1.0/clobak-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "REPLACE_WITH_REAL_SHA256_AFTER_RELEASE"
    end
  end

  def install
    bin.install "clobak"
  end

  test do
    assert_match "clobak", shell_output("#{bin}/clobak --help")
  end
end
