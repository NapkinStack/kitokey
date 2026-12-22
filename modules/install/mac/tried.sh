# Sourced by identities.sh and store.sh (D140): a step that fails says its cause in one `::error::` annotation, which
# the run's page shows without its log — the check, and the secret it reads by its NAME. What a tool prints is never
# relayed, whole or cut: it may hold a value; its known sentences are read here, any other is said by its exit code.
failed() { # failed <what stopped>
  echo "::error::$1"
  exit 1
}
stuck=$(mktemp -u) # a tool stopped by `within`: its stack, from macOS's `sample`; .agent: SecurityAgent, if it ran. `why` removes both
within() { # within <seconds> <command…>: past them its stack is read, then it is stopped, exit 142 (a Mac has no `timeout`)
  perl -e 'my ($stuck, $limit) = splice @ARGV, 0, 2;
    my $tool = fork // exit 127;
    if (!$tool) { exec @ARGV or exit 127 }
    if (!eval { local $SIG{ALRM} = sub { die }; alarm $limit; waitpid $tool, 0; alarm 0; 1 }) {
      my $reader = fork; # its alarm outlives the exec: `sample` is stopped too, after 30 s at most
      if (defined $reader && !$reader) { alarm($limit < 30 ? $limit : 30); exec "exec sample $tool 1 -file $stuck >/dev/null 2>&1" or exit 127 }
      waitpid $reader, 0 if $reader;
      system "pgrep -x SecurityAgent >$stuck.agent";
      kill "KILL", $tool; waitpid $tool, 0; exit 142;
    }
    exit($? & 127 ? 128 + ($? & 127) : $? >> 8)' "$stuck" "$@"
}
graph() { # the stopped tool's call graph alone: `sample` writes the process's path and more above it
  sed -n '/^Call graph:/,/^$/p' "$stuck" 2>/dev/null
}
waited() { # the functions the stopped tool's first thread waited in, the innermost first: names alone, never a value
  graph | awk '/Thread_/ && ++threads > 1 { exit } / \(in / { print }' |
    sed -E 's/^[^[:alnum:]_]*[0-9]+ +//; s/  \(in ([^)]*)\).*/ (\1)/' | tail -8 | sed '1!G;h;$!d' | paste -sd '<' - | sed 's/</ < /g'
}
why() { # why <the tool's output> <its exit code>
  if [ "$2" = 142 ]; then
    graph >&2 # to the log
    local agent="not running" where
    where=$(waited)
    if [ -s "$stuck.agent" ]; then agent=running; fi
    rm -f "$stuck" "$stuck.agent"
    echo "no answer within ${TRIED_WITHIN:-300} s, stopped while in: ${where:-no stack read}; SecurityAgent (the keychain's prompt) $agent"
    return
  fi
  case $1 in
    *"MAC verification failed"*) echo "macOS could not open it with this password" ;;
    *"Unknown format"*) echo "not a p12" ;;
    *"already exists in the keychain"*) echo "its certificate is already in the keychain: both p12 hold the same one" ;;
    *"no identity found"*) echo "no identity it can sign with: none by that name, or one not valid (expired, its chain to Apple incomplete)" ;;
    *"unable to build chain"*) echo "its certificate's chain to Apple is incomplete" ;;
    *errSecInternalComponent*) echo "the keychain refused its private key" ;;
    *) echo "exit $2" ;;
  esac
}
tried() { # tried <what> <command…>: nothing said when it holds
  local what=$1 out code=0
  shift
  out=$(within "${TRIED_WITHIN:-300}" "$@" 2>&1) || code=$?
  [ "$code" = 0 ] || failed "$what: $(why "$out" "$code")"
}
