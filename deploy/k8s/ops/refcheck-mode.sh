#!/usr/bin/env bash
# Switches the reference check between the canary's way and the full build's, in one rollout (fix list C11; C-119, C-122,
# C-131). The two settings must change together: with the in-block check off and core's re-runs off nothing is checked;
# with both on a sampled day is checked twice, and left on in-block for the full build it costs about 1,000 node-hours.
#
# usage: refcheck-mode.sh build|canary [--dry-run] [--stride N] [--profile P]
#   build    the full build: the in-block check OFF in both day-block ScaledJobs (50-keda.yaml VYREON_REFCHECK "off"),
#            core's re-runs ON (20-core.yaml VYREON_CORE_REFCHECK_RERUN_HOURS "1"), the profile's plan `sample` with every
#            Nth built day sampled as it lands (`--stride`, 50 by default, C-122), then checked: the plan and stride read
#            back from core.refcheck_plan, the live ScaledJobs' VYREON_REFCHECK read back
#   canary   the canary: the in-block check ON, core's re-runs "off" (the plan is left as it is: a canary day is checked
#            under either plan, C-119)
#   --dry-run  the manifests' changes and the diff against the live objects only; nothing written or applied
#
# It edits the two manifests in this checkout (they are the record: a release applies them), applies 50-keda.yaml with the
# live ScaledJobs' worker image and engine build in place of its placeholders (as release.sh step 7 does, nothing else
# changed), then 20-core.yaml through apply-core.sh, then the plan through core's command. Commit the two manifests after.
# Refuses, applying nothing, when the live image or build cannot be read, or the manifests hold the setting in other
# than the two known places. Needs KUBECONFIG; tools: kubectl, sed, grep, diff.
set -euo pipefail
NS=vyreon
DRY=0 STRIDE=50 PROFILE=FREE_REPORT_64 MODE=""
while (($#)); do
  case "$1" in
    build|canary) MODE=$1 ;;
    --dry-run) DRY=1 ;;
    --stride) STRIDE=$2; shift ;;
    --profile) PROFILE=$2; shift ;;
    -h|--help) sed -n '2,/^set -euo/p' "$0" | sed '$d'; exit 0 ;;
    *) echo "refcheck-mode.sh: unknown argument $1" >&2; exit 2 ;;
  esac
  shift
done
[[ -n $MODE ]] || { echo "refcheck-mode.sh: build or canary" >&2; exit 2; }
[[ $STRIDE =~ ^[1-9][0-9]*$ ]] || { echo "refcheck-mode.sh: --stride is a whole number from 1" >&2; exit 2; }
: "${KUBECONFIG:?set KUBECONFIG to the kubeconfig of the cluster}"
K8S=$(cd "$(dirname "$0")/.." && pwd)
refuse() { echo "refcheck-mode.sh: REFUSED, nothing applied: $*" >&2; exit 1; }
if [[ $MODE == build ]]; then INBLOCK=off RERUN=1; else INBLOCK=on RERUN=off; fi

# the manifests as they will be: the in-block switch of the two day-block ScaledJobs, core's re-run hours
[[ $(grep -c -- '- {name: VYREON_REFCHECK, value: "' "$K8S/50-keda.yaml") == 2 ]] \
  || refuse "50-keda.yaml does not hold VYREON_REFCHECK exactly twice (the two day-block ScaledJobs)"
[[ $(grep -c -- '- name: VYREON_CORE_REFCHECK_RERUN_HOURS' "$K8S/20-core.yaml") == 1 ]] \
  || refuse "20-core.yaml does not hold VYREON_CORE_REFCHECK_RERUN_HOURS once"
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
sed -E "s/(- \{name: VYREON_REFCHECK, value: \")[a-z]+(\"\})/\1$INBLOCK\2/" "$K8S/50-keda.yaml" > "$T/50-keda.yaml"
sed -E "/- name: VYREON_CORE_REFCHECK_RERUN_HOURS/{n;s/(value: \")[^\"]*(\")/\1$RERUN\2/}" "$K8S/20-core.yaml" > "$T/20-core.yaml"
echo "the manifests for the $MODE (in-block $INBLOCK, re-runs $RERUN):"
diff -u "$K8S/50-keda.yaml" "$T/50-keda.yaml" | sed 's/^/  /' || true
diff -u "$K8S/20-core.yaml" "$T/20-core.yaml" | sed 's/^/  /' || true

# the live worker image and engine build of the day-block ScaledJobs, in place of 50-keda.yaml's placeholders
IMAGE=$(kubectl -n "$NS" get scaledjob day-block -o jsonpath='{.spec.jobTargetRef.template.spec.containers[0].image}') \
  || refuse "the live ScaledJob day-block cannot be read"
BUILD=$(kubectl -n "$NS" get scaledjob day-block -o jsonpath='{.spec.triggers[0].metadata.query}' | grep -oE "'[0-9a-f]+\+[0-9a-f]+'" | tr -d "'" || true)
[[ $IMAGE == */vyreon-worker:* ]] || refuse "the live worker image is not a registry image of vyreon-worker (read: '$IMAGE')"
[[ -n $BUILD ]] || refuse "the live engine build cannot be read from the day-block ScaledJob's trigger"
sed -e "s#VYREON_WORKER_IMAGE#$IMAGE#g" -e "s#VYREON_ENGINE_BUILD#$BUILD#g" "$T/50-keda.yaml" > "$T/50-keda.rendered.yaml"
! grep -qE 'VYREON_WORKER_IMAGE|VYREON_ENGINE_BUILD' "$T/50-keda.rendered.yaml" || refuse "a placeholder remains in 50-keda.yaml"
echo "50-keda.yaml with $IMAGE and $BUILD against the live objects (kubectl diff):"
rc=0
out=$(kubectl diff -f "$T/50-keda.rendered.yaml" 2>&1) || rc=$?
((rc <= 1)) || refuse "kubectl diff failed (exit $rc): $out"
if [[ -n $out ]]; then sed 's/^/  /' <<<"$out"; else echo "  (no change)"; fi
bash "$K8S/ops/apply-core.sh" --dry-run "$T/20-core.yaml"
if ((DRY)); then
  echo "dry run: nothing written or applied"
  exit 0
fi

cp "$T/50-keda.yaml" "$K8S/50-keda.yaml"
cp "$T/20-core.yaml" "$K8S/20-core.yaml"
kubectl apply -f "$T/50-keda.rendered.yaml"
bash "$K8S/ops/apply-core.sh" "$K8S/20-core.yaml"
core() { kubectl -n "$NS" exec -c core deploy/vyreon-core -- vyreon-core "$@"; }
sql() { kubectl -n "$NS" exec vyreon-pg-1 -c postgres -- psql -X -A -t -F ' ' -d vyreon -c "$1"; }
if [[ $MODE == build ]]; then
  core refcheck plan "$PROFILE" sample
  core refcheck stride "$PROFILE" "$STRIDE"
  PLAN=$(sql "SELECT mode, stride FROM core.refcheck_plan WHERE profile_id = '$PROFILE'")
  [[ $PLAN == "sample $STRIDE" ]] || { echo "refcheck-mode.sh: the plan reads '$PLAN', not 'sample $STRIDE'" >&2; exit 1; }
  echo "the plan: sample, every ${STRIDE}th built day (read back)"
fi
for sj in day-block day-block-daily; do
  v=$(kubectl -n "$NS" get scaledjob "$sj" -o jsonpath='{.spec.jobTargetRef.template.spec.containers[0].env[?(@.name=="VYREON_REFCHECK")].value}')
  [[ $v == "$INBLOCK" ]] || { echo "refcheck-mode.sh: $sj's VYREON_REFCHECK reads '$v', not '$INBLOCK'" >&2; exit 1; }
done
echo "applied: in-block $INBLOCK on both day-block ScaledJobs, re-runs $RERUN; commit deploy/k8s/50-keda.yaml and 20-core.yaml"
