"""D140: what the Mac's run summary says when a build was uploaded, then failed by a check after it: TestFlight is
offered no such build. STEPS is the job's `steps` context; the failed step's name is read from the workflow."""
import json, os, re, sys

workflow = open(sys.argv[1], encoding="utf-8").read()
names = {step: name for name, step in re.findall(r"^ +- name: (.+)\n +id: (\S+)$", workflow, re.M)}
failed = [names.get(step, step) for step, said in json.loads(os.environ["STEPS"]).items() if said.get("outcome") == "failure"]
print(f"TestFlight skipped: {failed[0] if failed else 'a check after the upload'} failed.")
