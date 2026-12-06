# WRONG: eval on anything a user can influence
mode=$(cat /tmp/mode)
eval "run_$mode"                 # mode file is attacker-controlled

# RIGHT: validate against an allow-list, never eval input
case "$(cat /tmp/mode)" in
  full|incremental) run_backup "$mode" ;;
  *) echo "unknown mode" >&2; exit 1 ;;
esac