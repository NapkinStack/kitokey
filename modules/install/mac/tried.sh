# Sourced by identities.sh and store.sh (D140): a step that fails says its cause in one `::error::` annotation, which
# the run's page shows without its log — the check, and the secret it reads by its NAME. What a tool prints is never
# relayed, whole or cut: it may hold a value; its known sentences are read here, any other is said by its exit code.
failed() { # failed <what stopped>
  echo "::error::$1"
  exit 1
}
within() { # within <seconds> <command…>: stopped past them, exit 142 (SIGALRM; a Mac has no `timeout`)
  perl -e 'alarm shift; exec @ARGV or exit 127' "$@"
}
why() { # why <the tool's output> <its exit code>
  if [ "$2" = 142 ]; then
    echo "no answer within ${TRIED_WITHIN:-300} s, stopped: it may wait for the keychain's leave to use its key, which no one gives here"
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
