# 10. CRDs and operators

A CRD adds a new kind of object to Kubernetes. A controller is the loop that watches it. Together they are an operator: your operations steps, written as a loop like the ones in chapter 1.

This is the line between using Kubernetes and building on it.

## First ask: do you need one?

If Helm can install it, don't write an operator. It is worth it when there is work to do **all the time** after the install: watch the state, upgrade in order, replace what failed. A model release platform is like that. It gets weights, warms up, sends a little traffic first and rolls back on errors, and every step must wait for a result.

## CRDs

A CRD says which fields the new object has. After you install it, `kubectl get modeldeployment` works, and you get permissions, watches and validation for free.

- Put simple checks on the fields (minimum, required). The API server refuses bad objects.
- Use CEL for rules across fields. If that is not enough, write an admission webhook. Keep webhooks for last: if one is down, it blocks every request it covers.

## Rules for Reconcile

The core of a controller is one function. It gets the name of an object and changes the real world to match the object's spec.

```go
func (r *Reconciler) Reconcile(ctx context.Context, req ctrl.Request) (ctrl.Result, error) {
	var md servingv1.ModelDeployment
	if err := r.Get(ctx, req.NamespacedName, &md); err != nil {
		return ctrl.Result{}, client.IgnoreNotFound(err) // deleted: nothing to do
	}
	// 1. Create or update the Deployment and Service to match md.Spec
	// 2. See how they are doing, and write it to md.Status
	return ctrl.Result{}, nil // returning an error retries with backoff
}
```

- **Idempotent:** it can be called again at any time, and you don't control how often. Ten runs must give the same result as one.
- **It does not ask what happened.** You get only a name and no event type, on purpose. Compare from the start every time.
- **Don't sleep inside it.** If something is not ready, return. The next change calls you again, or you ask for a time with `RequeueAfter`.
- **The user owns spec, and the controller owns status.** The controller does not change spec.

## Ownership and cleanup

- Set an ownerReference on child objects. When the parent is deleted, Kubernetes deletes them too. You write no code for this.
- It cannot delete things **outside** the cluster, such as cloud disks or DNS records. Use a **finalizer** for those. The object stays in a “being deleted” state until you clean up and remove the finalizer.
- If an object is stuck in `Terminating`, the controller that owns the finalizer is probably not running.

## Writing status

Use `conditions`: a type, whether it is true, a reason, and a sentence for people. Add `observedGeneration` to say which version of spec this status describes. Without it, users can't tell “the new version is ready” from “nobody has looked at the new version yet”.

## Two controllers at once

- In production, run two copies with **leader election**, so only one works at a time.
- Even then, someone else may write the same object. Every write carries a `resourceVersion`, and an old one returns 409. You don't need to handle it. Return the error, and the next try works.

## Hands-on

Use Kubebuilder to write a `ModelDeployment`. Its spec has a model name, an image and a number of replicas. The controller creates a Deployment and a Service. The status has the number of ready pods and a `Ready` condition.

```bash
mkdir model-operator && cd model-operator
kubebuilder init --domain example.com --repo example.com/model-operator
kubebuilder create api --group serving --version v1alpha1 --kind ModelDeployment
# edit api/v1alpha1/modeldeployment_types.go and Reconcile in internal/controller/
make generate manifests install run
```

Always run `make generate` after you change the types, or the code does not compile.

Write five test cases before the code: create it; delete the Deployment by hand; switch to an image that does not exist; reconcile the same object twice; delete the `ModelDeployment`.

<details>
<summary>Results of the five cases with a very small version</summary>

I wrote about 80 lines only to check that this exercise works. It is not in the repo, so that you don't copy it.

- Create: the Deployment and Service appeared, and `Ready` was `True`.
- Delete the Deployment by hand: it came back within 5 seconds.
- An image that does not exist: the 2 old pods kept running. After the deadline, status said `ProgressDeadlineExceeded` and named the ReplicaSet.
- One full run called Reconcile 17 times: 1 create, 1 update, and 15 that changed nothing. This is why it must be idempotent.
- Delete the `ModelDeployment`: the Deployment and Service disappeared with no cleanup code.

</details>

## Check yourself

- All five cases pass as automatic tests in CI.
- Why does Reconcile not get told “this is a create” or “this is a delete”?
- The controller is down for an hour, and the user changes spec three times. What happens when it comes back?
- Look at the controller's logs. When nobody changes anything, it should not keep updating objects. If it does, it is fighting with default values.

## Read next

- [Kubebuilder Quick Start](https://book.kubebuilder.io/quick-start) and [Good Practices](https://book.kubebuilder.io/reference/good-practices).
- [Operator pattern](https://kubernetes.io/docs/concepts/extend-kubernetes/operator/) and [Finalizers](https://kubernetes.io/docs/concepts/overview/working-with-objects/finalizers/), both very short.
