#!/usr/bin/env bash
# D180, in ppa/check.sh's container, the PPA added: `install`, kitokey installed with apt, its
# desktop entry and each program saying $version; `before`, the version the PPA holds installed and
# used as a user does, the home kept as it then is; `after`, `apt upgrade` to $version, the home as
# it was, and Kitokey started again reading the meetings and settings it left, playing the meeting,
# no model to download again; /tmp/kitokey.deb there, that package in the place of the PPA's. Run as root,
# given $tools, $driver and $version.
set -uo pipefail
export DEBIAN_FRONTEND=noninteractive
installed() { dpkg-query -W -f '${Version}' kitokey 2>/dev/null | sed 's/-[^-]*$//'; }
says() {
  check "the desktop entry is there" "test -f /usr/share/applications/com.napkinstack.Kitokey.desktop"
  programs='kitokey kitokey-capture kitokey-transcription kitokey-voices kitokey-summary kitokey-export kitokey-send'
  # A .deb made before the tag: only Kitokey itself says its version there, the tag's build tells the others.
  [ ! -f /tmp/kitokey.deb ] || programs=kitokey
  for program in $programs; do
    check "$program says $version" "test \"\$($program --version)\" = \"$program $version\""
  done
}
case ${1:?install, before or after} in
  install)
    failed=0
    check() { if eval "$2"; then echo "  ok    $1"; else echo "  FAIL  $1"; failed=1; fi; }
    check "apt install kitokey, from the PPA" "apt-get install -y -qq kitokey >/tmp/add.log 2>&1 || { tail -5 /tmp/add.log; false; }"
    check "the version installed is $version" "test \"\$(installed)\" = \"$version\""
    says ;;
  before)
    source /as-user.sh
    check "kitokey installed from the PPA" "apt-get install -y -qq kitokey >/tmp/add.log 2>&1 || { tail -5 /tmp/add.log; false; }"
    echo "  (kitokey $(installed) before the upgrade)"
    first_use
    keeps_more
    reads_again
    plays_with_what_is_there
    snapshot > /tmp/kept-before
    check "Kitokey is not running before the upgrade" "! pgrep -x kitokey >/dev/null" ;;
  after)
    source /as-user.sh
    previous=$(installed)
    # Given a .deb, it is laid over the PPA's: once that version is published, the PPA's own is the later of the two.
    upgrade='apt-get upgrade -y -qq'
    [ ! -f /tmp/kitokey.deb ] || upgrade='apt-get install -y -qq --allow-downgrades /tmp/kitokey.deb'
    check "upgraded with apt, kitokey $previous to $version" "apt-get update -qq && $upgrade >/tmp/upgrade.log 2>&1 && test \"\$(installed)\" = \"\$version\" || { tail -5 /tmp/upgrade.log; false; }"
    says
    check "the meetings and the settings stay as they were" "test \"\$(snapshot)\" = \"\$(cat /tmp/kept-before)\""
    reads_again
    plays_with_what_is_there ;;
esac
exit $failed
