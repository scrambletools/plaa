#!/usr/bin/env python3
"""Sends a published release's MSIs to the Microsoft Store as an update.

  scripts/store-submit.py APP TAG [--submit]

The Store's product takes its installers from their addresses on the GitHub
release, so an update is a new address for each processor's MSI. The rest of
each package, such as its languages, stays as the Store has it. Without
--submit it only shows what would change.

The product has to exist, with a first submission made by hand in Partner
Center; see docs/RELEASING.md. Reads STORE_TOKEN, a token for
https://api.store.microsoft.com, MSSTORE_PRODUCT_ID, MSSTORE_SELLER_ID and
GITHUB_REPOSITORY. The API is described at
https://learn.microsoft.com/windows/apps/publish/store-submission-api
"""

import argparse
import copy
import json
import os
import re
import sys
import time
import urllib.error
import urllib.request

API = os.environ.get("STORE_API", "https://api.store.microsoft.com")
GITHUB = os.environ.get("GITHUB_SERVER_URL", "https://github.com")
# Each processor's name in the MSIs' names, and in the Store.
ARCHITECTURES = {"x64": "X64", "arm64": "Arm64"}
# The Store downloads and checks the packages before they can be submitted.
READY_TIMEOUT = 45 * 60
POLL = float(os.environ.get("STORE_POLL", "20"))


def fail(message):
    sys.exit(f"store-submit.py: {message}")


def setting(name):
    return os.environ.get(name) or fail(f"{name} is not set; see docs/RELEASING.md")


class Store:
    def __init__(self, product, seller, token):
        self.base = f"{API}/submission/v1/product/{product}"
        self.headers = {
            "Authorization": f"Bearer {token}",
            "X-Seller-Account-Id": seller,
            "Content-Type": "application/json",
        }

    def call(self, method, path, body=None):
        """The whole answer to a request, waiting when the Store asks to."""
        # An empty body has a length, which a POST needs.
        data = json.dumps(body).encode() if body is not None else (b"" if method == "POST" else None)
        for attempt in range(5):
            request = urllib.request.Request(
                f"{self.base}/{path}", data=data, headers=self.headers, method=method
            )
            try:
                with urllib.request.urlopen(request, timeout=120) as response:
                    return json.load(response)
            except urllib.error.HTTPError as error:
                # Only a refusal to take the request now is safe to repeat.
                if error.code == 429 and attempt < 4:
                    time.sleep(int(error.headers.get("Retry-After") or 30))
                    continue
                text = error.read().decode(errors="replace")[:2000]
                fail(f"{method} {path}: HTTP {error.code}: {text}")

    def ask(self, method, path, body=None):
        """What a request that has to succeed answers with."""
        answer = self.call(method, path, body)
        if not answer.get("isSuccess"):
            fail(f"{method} {path}: {problems(answer) or 'refused'}")
        for error in answer.get("errors") or []:
            print(f"{path}: {error.get('code')}: {error.get('message')}")
        return answer.get("responseData") or {}

    def wait_until_ready(self):
        deadline = time.monotonic() + READY_TIMEOUT
        while True:
            answer = self.call("GET", "status")
            # While the Store fetches the packages it lists them as errors
            # too, all but this one of which pass.
            fatal = [
                error
                for error in answer.get("errors") or []
                if error.get("target") != "packages" or error.get("code") == "packageuploaderror"
            ]
            if fatal or not answer.get("isSuccess"):
                fail(f"the Store does not take the draft: {problems(answer) or 'refused'}")
            if (answer.get("responseData") or {}).get("isReady"):
                return
            if time.monotonic() > deadline:
                fail(f"the draft is still not ready: {problems(answer) or 'no reason given'}")
            time.sleep(POLL)


def problems(answer):
    return "; ".join(
        f"{error.get('code')}: {error.get('message')} ({error.get('target')})"
        for error in answer.get("errors") or []
    )


def updated(packages, urls):
    """The Store's packages with the release's addresses, by processor.

    A processor the Store has no package for yet gets a copy of another's.
    """
    result, left = [], dict(urls)
    for package in packages:
        names = [name.lower() for name in package.get("architectures") or []]
        if len(names) != 1 or names[0] not in left:
            fail(f"the Store has a package this release has no MSI for: {json.dumps(package)}")
        result.append({**copy.deepcopy(package), "packageUrl": left.pop(names[0])})
    if not result:
        fail("the product has no packages; make its first submission in Partner Center")
    for arch, url in left.items():
        result.append(
            {**copy.deepcopy(result[0]), "architectures": [ARCHITECTURES[arch]], "packageUrl": url}
        )
    for package in result:
        # The Store numbers the packages anew each time.
        package.pop("packageId", None)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("app")
    parser.add_argument("tag")
    parser.add_argument("--submit", action="store_true")
    args = parser.parse_args()
    if not re.fullmatch(r"v\d+\.\d+\.\d+", args.tag):
        fail(f"{args.tag} is not a release's tag")
    version = args.tag[1:]
    repository = setting("GITHUB_REPOSITORY")
    store = Store(setting("MSSTORE_PRODUCT_ID"), setting("MSSTORE_SELLER_ID"), setting("STORE_TOKEN"))

    files = f"{GITHUB}/{repository}/releases/download/{args.tag}"
    urls = {arch: f"{files}/{args.app}-{version}-{arch}.msi" for arch in ARCHITECTURES}
    for url in urls.values():
        try:
            urllib.request.urlopen(urllib.request.Request(url, method="HEAD"), timeout=60).close()
        except urllib.error.HTTPError as error:
            fail(f"{url}: HTTP {error.code}")

    ongoing = store.ask("GET", "status").get("ongoingSubmissionId")
    packages = store.ask("GET", "packages").get("packages") or []
    wanted = updated(packages, urls)
    old = [package.get("packageUrl") for package in packages]
    new = [package["packageUrl"] for package in wanted]
    print("The Store has:", *old, sep="\n  ")
    print("This release has:", *new, sep="\n  ")
    if ongoing:
        fail(f"submission {ongoing} is still with the Store; run this again once it is through")
    if not args.submit:
        print("Nothing sent: --submit was not given")
        return

    # A run that failed after this step left the addresses in the draft.
    if old != new:
        store.ask("PUT", "packages", {"packages": wanted})
    store.ask("POST", "packages/commit")
    store.wait_until_ready()
    submission = store.ask("POST", "submit").get("submissionId")
    if not submission:
        fail("the Store took the submission without giving its number; look in Partner Center")
    status = store.ask("GET", f"submission/{submission}/status")
    if status.get("hasFailed"):
        fail(f"submission {submission} failed; Partner Center says why")
    print(f"Submitted {args.app} {version} as {submission}; certification can take days")


if __name__ == "__main__":
    main()
