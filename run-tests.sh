#!/bin/sh
# Run inside the Alpine test container from the repository root.
set -eu -o pipefail

workers=${WORKERS:-4}
if ! [ "$workers" -ge 1 ] 2>/dev/null || [ "$workers" -gt 64 ]; then
    echo "WORKERS must be an integer from 1 to 64" >&2
    exit 2
fi

# LoadModule repeatedly opens these files. Copy them once per run to avoid
# repeated reads across the host mount, while keeping the checkout read-only.
root=$(mktemp -d)
mkdir "$root/src" "$root/.workers"
for path in .busted * src/*; do
    case "$path" in src|src/Modules) continue ;; esac
    ln -s "$PWD/$path" "$root/$path"
done
cp -R src/Modules "$root/src/"

# Assign the largest specs first to the worker with the fewest bytes so far.
# Busted changes to src before resolving the explicit spec paths.
find spec -type f -name '*_spec*.lua' -exec stat -c '%s %n' {} + |
    LC_ALL=C sort -k1,1nr -k2,2 |
    awk -v workers="$workers" -v root="$root" '
        # Busted relaunches under LuaJIT and splits paths with special characters.
        NF != 2 || $2 !~ /^[a-zA-Z0-9_.\/-]+$/ {
            print "Unsupported spec path, run the serial suite instead: " $0 > "/dev/stderr"
            exit 1
        }
        {
            worker = 1
            for (i = 2; i <= workers; i++)
                if (bytes[i] + 0 < bytes[worker] + 0) worker = i
            bytes[worker] += $1
            print "../" $2 > (root "/.workers/" worker)
        }
        END {
            if (!NR) {
                print "No specs found" > "/dev/stderr"
                exit 1
            }
        }
    '

cd "$root"
pids=""
for list in .workers/*; do
    set --
    while IFS= read -r spec; do
        set -- "$@" "$spec"
    done < "$list"
    busted --lua=luajit "$@" > "$list.log" 2>&1 &
    pids="$pids $!"
done

# Let every worker finish and keep each worker's diagnostics together.
status=0
for pid in $pids; do
    wait "$pid" || status=1
done
cat .workers/*.log
exit "$status"
