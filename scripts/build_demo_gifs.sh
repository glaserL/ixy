SCRIPT=$(realpath "$0")
SCRIPTPATH=$(dirname "$SCRIPT")
GIT_ROOT=$(dirname "$SCRIPTPATH")

for TAPE_FILE in "$SCRIPTPATH"/vhs/*.tape; do
  BASE=$(basename "$TAPE_FILE")
  BASE="${BASE%.tape}"
  vhs "$TAPE_FILE" -o "$GIT_ROOT"/assets/"$BASE".gif #-q
done
