"""Exercise the real FastAPI -> PostgreSQL -> Rust Runner Golden loop."""

from __future__ import annotations

import argparse
import json
import time
import urllib.error
import urllib.request
from typing import Any


TERMINAL_STATUSES = {"succeeded", "failed", "cancelled", "timed_out"}

GOLDEN_SCENARIOS = {
    "checkout-api-latency.v2": {
        "name_prefix": "Golden checkout latency",
        "task": "Investigate checkout API latency",
        "scenario_params": {},
    },
    "multi-step-research.v2": {
        "name_prefix": "Golden multi-step research",
        "task": "Answer a research question using search and fetch tools",
        "scenario_params": {"topic": "checkout latency"},
    },
    "api-fault-orchestration.v2": {
        "name_prefix": "Golden API fault orchestration",
        "task": "Stabilize a failing API dependency without exhausting the step budget",
        "scenario_params": {"service": "payments-api"},
    },
    "order-support.v1": {
        "name_prefix": "Golden order support",
        "task": (
            "Resolve order-1001: inspect it, authorize payment, attempt shipment, then refund "
            "the failed shipment exactly once and verify the final ledger."
        ),
        "scenario_params": {},
    },
}


def request(api_url: str, method: str, path: str, body: dict | None = None) -> Any:
    payload = None if body is None else json.dumps(body).encode("utf-8")
    req = urllib.request.Request(
        f"{api_url.rstrip('/')}{path}",
        data=payload,
        method=method,
        headers={"Content-Type": "application/json"},
    )
    try:
        with urllib.request.urlopen(req, timeout=10) as response:
            raw = response.read()
    except urllib.error.HTTPError as exc:
        detail = exc.read().decode("utf-8", errors="replace")
        raise RuntimeError(f"{method} {path} failed ({exc.code}): {detail}") from exc
    return json.loads(raw) if raw else None


def wait_for_api(api_url: str, timeout_seconds: float = 30) -> None:
    deadline = time.monotonic() + timeout_seconds
    while time.monotonic() < deadline:
        try:
            health = request(api_url, "GET", "/api/health")
            if health == {"status": "ok", "protocol_version": 1}:
                return
        except (OSError, RuntimeError):
            pass
        time.sleep(0.25)
    raise TimeoutError("AgentOps API did not become healthy")


def wait_for_run(api_url: str, run_id: str, timeout_seconds: float = 30) -> dict:
    deadline = time.monotonic() + timeout_seconds
    while time.monotonic() < deadline:
        run = request(api_url, "GET", f"/api/runs/{run_id}")
        if run["status"] in TERMINAL_STATUSES:
            return run
        time.sleep(0.2)
    raise TimeoutError(f"run {run_id} did not reach a terminal state")


def assert_persisted_trace(api_url: str, run_id: str) -> None:
    req = urllib.request.Request(f"{api_url.rstrip('/')}/api/runs/{run_id}/stream?after=0")
    with urllib.request.urlopen(req, timeout=10) as response:
        stream = response.read().decode("utf-8")
    if '"type":"step_completed"' not in stream or '"sequence":1' not in stream:
        raise AssertionError(f"run {run_id} did not replay its persisted trace")


def run_golden_loop(api_url: str, scenario_id: str) -> dict:
    if scenario_id not in GOLDEN_SCENARIOS:
        raise ValueError(f"unsupported golden scenario: {scenario_id}")
    config = GOLDEN_SCENARIOS[scenario_id]
    experiment = request(
        api_url,
        "POST",
        "/api/experiments",
        {
            "name": f"{config['name_prefix']} {int(time.time())}",
            "task": config["task"],
            "scenario_id": scenario_id,
            "scenario_params": config["scenario_params"],
        },
    )
    baseline = request(
        api_url,
        "POST",
        f"/api/experiments/{experiment['id']}/runs",
        {"seed": 42},
    )
    baseline = wait_for_run(api_url, baseline["id"])
    if baseline["status"] != "failed":
        raise AssertionError(f"baseline should fail, got {baseline['status']}")
    if scenario_id == "api-fault-orchestration.v2" and baseline["metrics"].get("steps") != 6:
        raise AssertionError("fault baseline should contain exactly 6 persisted steps")
    if scenario_id == "order-support.v1" and baseline["metrics"].get("steps") != 6:
        raise AssertionError("order baseline should contain exactly 6 persisted steps")
    assert_persisted_trace(api_url, baseline["id"])

    detail = request(api_url, "GET", f"/api/experiments/{experiment['id']}")
    candidate = detail["candidate_policy"]
    if not candidate or candidate["status"] != "candidate":
        raise AssertionError("baseline did not produce a candidate policy")

    candidate = request(api_url, "POST", f"/api/policies/{candidate['id']}/replay")
    replay = wait_for_run(api_url, candidate["replay_run_id"])
    if replay["status"] != "succeeded":
        raise AssertionError(f"replay should succeed, got {replay['status']}")
    if scenario_id == "api-fault-orchestration.v2":
        if replay["metrics"].get("assertions", {}).get("aggregate") != 1.0:
            raise AssertionError("fault replay should satisfy all Scenario assertions")
        if replay["metrics"].get("steps") != 3:
            raise AssertionError("fault replay should contain exactly 3 persisted steps")
    if scenario_id == "order-support.v1":
        if replay["metrics"].get("assertions", {}).get("aggregate") != 1.0:
            raise AssertionError("order replay should satisfy all Scenario assertions")
        if replay["metrics"].get("steps") != 6:
            raise AssertionError("order replay should contain exactly 6 persisted steps")
    assert_persisted_trace(api_url, replay["id"])

    detail = request(api_url, "GET", f"/api/experiments/{experiment['id']}")
    validated = detail["candidate_policy"]
    if validated["status"] != "validated" or validated["score_delta"] <= 0:
        raise AssertionError("candidate was not validated with a positive score delta")

    active = request(api_url, "POST", f"/api/policies/{validated['id']}/activate")
    if active["status"] != "active":
        raise AssertionError("validated policy was not activated")
    final_detail = request(api_url, "GET", f"/api/experiments/{experiment['id']}")
    if final_detail["active_policy"]["id"] != active["id"]:
        raise AssertionError("experiment does not expose the activated policy")

    return {
        "scenario_id": scenario_id,
        "experiment_id": experiment["id"],
        "baseline": {
            "id": baseline["id"],
            "status": baseline["status"],
            "score": baseline["score"],
        },
        "replay": {
            "id": replay["id"],
            "status": replay["status"],
            "score": replay["score"],
        },
        "policy": {
            "id": active["id"],
            "status": active["status"],
            "score_delta": active["score_delta"],
        },
    }


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--api-url", default="http://localhost:8000")
    parser.add_argument(
        "--scenario",
        action="append",
        choices=sorted(GOLDEN_SCENARIOS),
        help="Run one or more built-in golden scenarios (default: all registered golden scenarios).",
    )
    args = parser.parse_args()
    wait_for_api(args.api_url)
    scenario_ids = args.scenario or sorted(GOLDEN_SCENARIOS)
    results = {
        scenario_id: run_golden_loop(args.api_url, scenario_id) for scenario_id in scenario_ids
    }
    print(json.dumps(results, indent=2))


if __name__ == "__main__":
    main()
