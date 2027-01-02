# Kubernetes from use to build

For backend engineers who already use Deployments and have set up pod environments. The goal is to go from using Kubernetes to building on it. The weight is on what an inference platform needs.

**The main idea:** Kubernetes is a database plus a set of loops that change the real world to match its records. Chapter 1 explains this. The other ten chapters are examples of it.

## Part 1: The core model

1. [The control loop](01_control_loop.md): how a record becomes a process, and what stops when each part dies
2. [Pods and resources](02_pod_resources.md): requests, limits, QoS and signals
3. [Debugging](03_debugging.md): five gates, and how to find the one that is stuck

## Part 2: Running a service well

4. [Rollouts that drop nothing](04_rollouts.md): probes, preStop, graceful shutdown and PDBs
5. [Networking](05_networking.md): Services, long connections and the Gateway API
6. [Storage and stateful programs](06_storage.md): volumes, StatefulSets and where to keep weights
7. [Access and isolation](07_access.md): RBAC, quotas and many teams on one cluster

## Part 3: Building a platform

8. [Scheduling and GPUs](08_scheduling_gpu.md): fragmentation, preemption, DRA and groups of pods
9. [Autoscaling](09_autoscaling.md): choosing a signal, spare capacity and cold starts
10. [CRDs and operators](10_operators.md): write a loop of your own
11. [Operations and scale](11_operations.md): dead nodes, upgrades and what breaks first

## How to use this book

Each chapter explains the ideas first. It always ends with the same three sections: **Hands-on**, **Check yourself** and **Read next**.

- Write down your guess before you run a lab. The places where you guess wrong are the ones to study.
- Answer the checks out loud. If you can't, go back and read again before you move on.
- If you already know a chapter, go straight to “Check yourself”. If you get everything right, skip the chapter and save the time for chapters 8 to 10.

**Time**, matched to the [weekly plan](../ai_engineer_prep_plan.md):

| Chapters | Hours | Week |
|---|---|---|
| 1, 2, 3 | 6 | Week 1 |
| 5 | 1.5 | Week 2 |
| 4, 6 | 5 | Week 4 |
| 7, 8 | 5 | Week 6 |
| 10 | 5 | Week 7 |
| 9 | 5 | Week 8 |
| 11 | 1.5 | Week 10 |

The total is 29 hours [COMPUTED]. The hours are estimates, so adjust them after Part 1. You can do chapter 5 before chapter 4. It only uses `model.yaml` from the chapter 4 lab, and you don't need to know rollouts first.

## Setup

You need Docker, [kind](https://kind.sigs.k8s.io/docs/user/quick-start/) and kubectl. Chapter 10 also needs Go and [Kubebuilder](https://book.kubebuilder.io/quick-start). Give Docker 8 GB of memory. All the files are in [labs/](labs/).

| File | Chapters |
|---|---|
| [kind.yaml](labs/kind.yaml) | All |
| [broken.yaml](labs/broken.yaml) | 3 |
| [Dockerfile](labs/Dockerfile), [model.yaml](labs/model.yaml), [client.yaml](labs/client.yaml), [stream_load.py](labs/stream_load.py) | 4, 5, 9 |
| [dra.yaml](labs/dra.yaml) | 8, needs Kubernetes 1.34 or newer |
| [autoscale.yaml](labs/autoscale.yaml) | 9, needs KEDA |

## What was run and what was not

The labs ran on January 2, 2027, on a 4-node kind cluster with Kubernetes 1.34.0. The docs were opened and checked the same day, at version 1.38.

- **Run:** every item in chapters 1 to 11 that has a result written under “Hands-on”.
- **Not run:** NetworkPolicy (the machine's kernel lacks a module), LeaderWorkerSet, Kueue, a real GPU or DRA driver, and real vLLM.
- The fake vLLM was built from the v1.2.0 source, because that machine could not pull the official image. It should behave the same, but the two were not compared.
- All numbers come from one 4-core machine. Use them to compare before and after a change, not as performance data.
