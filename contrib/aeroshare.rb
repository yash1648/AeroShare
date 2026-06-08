# typed: false
# frozen_string_literal: true

# Homebrew formula for AeroShare — Zero-config LAN file transfer.
#
#   brew install --HEAD ./contrib/aeroshare.rb
#
# Or from a tap (once published):
#   brew install yash1648/tap/aeroshare

class Aeroshare < Formula
  desc "Zero-config LAN file transfer — discover peers and transfer files at full network speed"
  homepage "https://github.com/yash1648/aeroshare"
  license "MIT"
  head "https://github.com/yash1648/aeroshare.git", branch: "main"

  depends_on "rust" => :build

  def install
    # Build with all features
    system "cargo", "install", *std_cargo_args("--features", "full")

    # Man page
    system bin/"aeroshare", "man", "--output", "aeroshare.1"
    man1.install "aeroshare.1"

    # Shell completions
    generate_completions_from_executable(bin/"aeroshare", "completions", shells: [:bash, :zsh, :fish])

    # Systemd service (Linux only)
    if OS.linux?
      (prefix/"lib/systemd/user").install "contrib/aeroshare.service"
    end
  end

  def caveats
    s = <<~EOS
      AeroShare is installed. Start the daemon with:

        aeroshare daemon

      Or run with the TUI:

        aeroshare tui

      See the man page for full usage:

        man aeroshare
    EOS

    if OS.linux?
      s += <<~EOS

        A systemd user service is available at:

          systemctl --user enable --now aeroshare
      EOS
    end

    s
  end

  test do
    assert_match "aeroshare", shell_output("#{bin}/aeroshare --version")
    assert_match "man", shell_output("#{bin}/aeroshare man 2>&1")
  end
end
