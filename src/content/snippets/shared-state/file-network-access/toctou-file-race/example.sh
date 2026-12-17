# SMELL: test then act -- classic TOCTOU window
if [ -f "$f" ]; then
  rm "$f"          # $f may have changed between test and rm
fi

# RIGHT: act and tolerate the race
rm -f "$f"         # idempotent: no error if it is already gone