# Unquoted, unset variables are the wild west
rm -rf $DIR/         # if DIR is empty: rm -rf /

# RIGHT: fail on unset vars, quote everything
set -euo nounset
: "${DIR:?DIR must be set}"
rm -rf "${DIR:?}/"   