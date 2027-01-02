"""Decide whether a Bash command may touch a cluster. Called by kubectl-guard.sh.

Reads the PreToolUse payload on stdin. Prints a deny decision, or nothing to
let the command through. Verbs are an allowlist, so a new or unknown one is
denied. It stops mistakes, not an attacker: it can't see inside a script file
or an encoded command.
"""
import json
import re
import shlex
import sys

CLIENTS = {"kubectl", "oc", "helm"}
SEPARATORS = set(";&|()`\n")

KUBE_READS = {"get", "describe", "logs", "events", "top", "explain", "diff", "wait",
              "version", "cluster-info", "api-resources", "api-versions", "kustomize",
              "options", "help", "completion"}
KUBE_SUBCOMMAND_READS = {
    "auth": {"can-i", "whoami"},
    "rollout": {"status", "history"},
    "config": {"view", "current-context", "get-contexts", "get-clusters", "get-users"},
    "plugin": {"list"},
}
# The mutating verbs that honor --dry-run. exec, edit and rollout do not.
KUBE_DRY_RUN = {"apply", "create", "replace", "patch", "scale", "autoscale", "expose", "run",
                "delete", "cordon", "uncordon", "drain", "taint", "annotate", "label", "set"}
HELM_READS = {"template", "lint", "list", "ls", "status", "history", "show", "search",
              "version", "env", "help"}
HELM_SUBCOMMAND_READS = {"get": {"values", "notes", "hooks", "metadata"}, "repo": {"list"}}
HELM_DRY_RUN = {"install", "upgrade", "uninstall", "delete", "rollback"}

# Global flags that take the next word as their value, so it isn't the verb.
VALUE_FLAGS = {"-n", "--namespace", "--context", "--kube-context", "--cluster", "--user",
               "--kubeconfig", "-s", "--server", "--token", "--as", "--as-group", "--as-uid",
               "--certificate-authority", "--client-certificate", "--client-key", "--cache-dir",
               "--request-timeout", "--tls-server-name", "--profile", "--profile-output", "-v",
               "--v", "--vmodule", "--username", "--password", "-l", "--selector", "-c",
               "--container", "-f", "--filename"}


class Denied(Exception):
    pass


def words(command):
    """Split like a shell, with each separator as its own word."""
    lexer = shlex.shlex(command.replace("\\\n", ""), posix=True, punctuation_chars="".join(SEPARATORS))
    lexer.whitespace = " \t\r"
    lexer.whitespace_split = True
    lexer.commenters = ""
    return list(lexer)


def client_name(word):
    name = word.rsplit("/", 1)[-1]
    return name if name in CLIENTS else None


def positionals(args):
    out, skip = [], False
    for arg in args:
        if skip:
            skip = False
        elif arg == "--":
            break
        elif arg.startswith("-"):
            skip = arg in VALUE_FLAGS
        else:
            out.append(arg)
    return out


def is_dry_run(args):
    if "--" in args:
        args = args[:args.index("--")]
    flags = [a for a in args if a == "--dry-run" or a.startswith("--dry-run=")]
    return bool(flags) and all(f in ("--dry-run", "--dry-run=client", "--dry-run=server") for f in flags)


def names_secret(resource):
    return any(re.fullmatch(r"secrets?(\.v1\.?)?", part.split("/")[0].lower())
               for part in resource.split(","))


def prints_objects(args):
    """True when a flag makes `get` print more than its table."""
    return any(re.match(r"-o|--output|--template|-[A-Za-z]*o(=|$|json|yaml|go|custom|name|wide)", a)
               for a in args)


def check_call(client, args):
    found = positionals(args)
    if not found:
        return
    verb, rest = found[0], found[1:]
    if client == "helm":
        reads, sub_reads, dry_run = HELM_READS, HELM_SUBCOMMAND_READS, HELM_DRY_RUN
    else:
        reads, sub_reads, dry_run = KUBE_READS, KUBE_SUBCOMMAND_READS, KUBE_DRY_RUN

    if verb in sub_reads:
        if rest and rest[0] not in sub_reads[verb]:
            raise Denied(f"'{client} {verb} {rest[0]}' is not on the read-only list.")
    elif verb in dry_run:
        if not is_dry_run(args):
            raise Denied(f"'{client} {verb}' changes the cluster.")
    elif verb not in reads:
        raise Denied(f"'{client} {verb}' is not on the read-only list.")

    if client == "helm":
        return
    raw = any(a.split("=")[0] == "--raw" for a in args)
    if verb == "config" and raw:
        raise Denied("This would print the kubeconfig's credentials.")
    if verb == "get" and ((raw and "secret" in " ".join(args).lower())
                          or (prints_objects(args) and any(map(names_secret, rest)))):
        raise Denied("This would print Secret values. Use 'kubectl describe secret NAME' to see the keys.")


def check(command, depth=0):
    if not re.search(r"\b(kubectl|oc|helm)\b", command):
        return
    if re.search(r"(\$\(|`)\s*(which|type|command)\b[^)`]*\b(kubectl|oc|helm)\b", command):
        raise Denied("Call kubectl by name, not through a lookup.")
    if depth > 5:
        raise Denied("The command is nested too deeply to check.")
    try:
        tokens = words(command)
    except ValueError:
        raise Denied("The quoting can't be read. Run the cluster command on its own.") from None

    segment = []
    for token in tokens + [";"]:
        if token and set(token) <= SEPARATORS:
            check_segment(segment, depth)
            segment = []
        else:
            segment.append(token)


def check_segment(segment, depth):
    for i, word in enumerate(segment):
        if client_name(word):
            if segment[0] in ("which", "type", "command") and segment[i - 1] in ("which", "type", "-v", "-V"):
                return
            check_call(client_name(word), segment[i + 1:])
            return
        if "=" in word and client_name(word.split("=", 1)[1]):
            raise Denied("Call kubectl by name, not through a variable or an alias.")
        if re.search(r"\s", word):   # a quoted command, as in bash -c '...'
            check(word, depth + 1)


def main():
    command = (json.load(sys.stdin).get("tool_input") or {}).get("command") or ""
    try:
        check(command)
    except Denied as why:
        reason = f"Blocked by kubectl-guard. {why} Print the command and let the user run it."
        print(json.dumps({"hookSpecificOutput": {
            "hookEventName": "PreToolUse", "permissionDecision": "deny",
            "permissionDecisionReason": reason}}))


if __name__ == "__main__":
    main()
