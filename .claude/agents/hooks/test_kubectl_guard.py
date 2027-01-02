#!/usr/bin/env python3
"""Tests for kubectl-guard.sh and the hook line that calls it. Stdlib only.

    python3 .claude/agents/hooks/test_kubectl_guard.py
"""
import json
import os
import re
import shutil
import subprocess
import tempfile
import textwrap
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
AGENT = os.path.join(HERE, "..", "kubernetes-specialist.md")

ALLOWED = r"""
kubectl get pods
kubectl -n shop describe pod x
kubectl get pods -n run
kubectl logs x --previous | grep -i delete | head
kubectl get pods | grep run
kubectl get pods -o json | jq '.items[] | select(.status.phase != "Running") | .metadata.name'
kubectl get events --sort-by=.lastTimestamp
kubectl rollout status deploy/x
kubectl explain deployment.spec
kubectl auth can-i create deployments --as=system:serviceaccount:ns:sa
kubectl auth can-i delete pods
kubectl config current-context
kubectl config view --minify -o jsonpath='{..namespace}'
kubectl apply -f x.yaml --dry-run=server
kubectl --context prod diff -f x.yaml
kubectl get secrets
kubectl describe secret db
kubectl get sealedsecrets -o yaml
helm template ./chart
helm get values rel
helm upgrade a b --dry-run
which kubectl
command -v kubectl && kubectl version --client
cat deploy/kubectl-notes.md
go test ./...
git commit -m "it's fine"
""".strip().splitlines()

DENIED = r"""
kubectl delete pod x
kubectl -n prod scale deploy x --replicas=0
kubectl --context prod --namespace shop delete pod x
kubectl rollout restart deploy/x
kubectl rollout undo deploy/x
kubectl exec pod -- rm /x --dry-run=client
kubectl edit deploy x --dry-run=client
kubectl certificate approve csr1
kubectl config use-context prod
kubectl port-forward pod/x 8080
kubectl some-new-verb x
/usr/local/bin/kubectl delete pod x
bash -c 'kubectl delete pod x'
bash -c "sh -c 'kubectl delete pod x'"
kubectl "delete" pod x
k=kubectl; $k delete pod x
alias k=kubectl
$(which kubectl) delete pod x
`command -v kubectl` delete pod x
echo $(kubectl delete pod x)
echo "done $(kubectl delete pod x)"
echo x | xargs kubectl delete pod
KUBECONFIG=a sudo kubectl delete pod x
for p in a b; do kubectl delete pod $p; done
kubectl delete pod x --dry-run=none
kubectl delete pod x --dry-run=client --dry-run=none
kubectl apply -f a.yaml --dry-run=client && kubectl apply -f a.yaml
kubectl get pods && kubectl delete pod x
kubectl get secret db -o yaml
kubectl get secret db -ojson
kubectl get secret db --output=json
kubectl get secret/db -o jsonpath='{.data.pw}'
kubectl get secret db --template='{{.data.pw}}'
kubectl get secrets,configmaps -o yaml
kubectl get secret -l 'app in (web)' -o yaml
kubectl get --raw /api/v1/namespaces/shop/secrets/db
kubectl config view --raw
helm upgrade a b
helm get manifest rel
kubectl get pods 'unclosed
""".strip().splitlines() + ["kubectl \\\n  delete pod x", "kubectl get pods\nkubectl delete pod x", "kubectl\tdelete pod x"]


def payload(command):
    return json.dumps({"tool_input": {"command": command}})


class Guard(unittest.TestCase):
    def denied(self, command):
        r = subprocess.run(["bash", os.path.join(HERE, "kubectl-guard.sh")], input=payload(command),
                           capture_output=True, text=True)
        self.assertEqual(r.returncode, 0, r.stderr)
        if not r.stdout:
            return False
        self.assertNotIn("failed", r.stdout)   # denied by a rule, not by a crash
        return json.loads(r.stdout)["hookSpecificOutput"]["permissionDecision"] == "deny"

    def test_allowed(self):
        for command in ALLOWED:
            with self.subTest(command=command):
                self.assertFalse(self.denied(command))

    def test_denied(self):
        for command in DENIED:
            with self.subTest(command=command):
                self.assertTrue(self.denied(command))

    def test_bad_payload_fails_closed(self):
        r = subprocess.run(["bash", os.path.join(HERE, "kubectl-guard.sh")], input="not json",
                           capture_output=True, text=True)
        self.assertIn('"deny"', r.stdout)


class HookLine(unittest.TestCase):
    """Runs the command from the agent's frontmatter, as Claude Code would."""

    def setUp(self):
        self.tmp = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, self.tmp)
        with open(AGENT, encoding="utf-8") as f:
            text = f.read()
        block = re.search(r"command: >-\n((?: {12}.*\n)+)", text).group(1)
        self.line = " ".join(textwrap.dedent(block).split("\n")).strip()

    def run_line(self, project_has, home_has):
        dirs = {}
        for name, has in (("project", project_has), ("home", home_has)):
            dirs[name] = os.path.join(self.tmp, name)
            os.makedirs(dirs[name])
            if has:
                shutil.copytree(HERE, os.path.join(dirs[name], ".claude", "agents", "hooks"))
        env = {**os.environ, "CLAUDE_PROJECT_DIR": dirs["project"], "HOME": dirs["home"]}
        return subprocess.run(["sh", "-c", self.line], input=payload("kubectl delete pod x"),
                              capture_output=True, text=True, env=env)

    def test_guard_in_the_project(self):
        self.assertIn('"deny"', self.run_line(True, False).stdout)

    def test_guard_only_in_home_after_a_sync(self):
        self.assertIn('"deny"', self.run_line(False, True).stdout)

    def test_no_guard_blocks(self):
        r = self.run_line(False, False)
        self.assertEqual(r.returncode, 2)
        self.assertIn("not found", r.stderr)


if __name__ == "__main__":
    unittest.main()
