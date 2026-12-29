#!/usr/bin/env python3
"""Puts a release's bundle in Google Play as a draft, and brings back the
APK that Google signed.

  scripts/play-draft.py PACKAGE VERSION BUNDLE APK [--submit [--may-review]]

The draft waits on the production track, where nobody gets it until a
person releases it in the Play Console. This script has no way to do that.
Nor does it send anything for review: it asks Google Play to hold the
changes until they are sent in the Play Console, and where Google Play
won't, or a review is under way, it stops and changes nothing. Only
--may-review, which needs the owner's approval, goes on without the hold.

APK is where the universal APK goes, signed by Google with the key phones
know the app by, so a copy from a website and one from Google Play update
each other. Without --submit it only shows what Google Play has.

The app has to exist, with a first bundle uploaded by hand in the Play
Console; see docs/RELEASING.md. Reads PLAY_TOKEN, a token for
https://www.googleapis.com/auth/androidpublisher. The API is described at
https://developers.google.com/android-publisher
"""

import argparse
import hashlib
import json
import os
import sys
import time
import urllib.error
import urllib.request

API = os.environ.get("PLAY_API", "https://androidpublisher.googleapis.com")
TRACK = "production"
# Google takes a while to make the APKs of a bundle.
READY_TIMEOUT = 20 * 60
POLL = float(os.environ.get("PLAY_POLL", "15"))


def fail(message):
    sys.exit(f"play-draft.py: {message}")


class Refused(Exception):
    def __init__(self, code, message):
        super().__init__(f"Google Play answered {code}: {message}")
        self.code = code
        self.message = message


class Play:
    def __init__(self, package, token):
        self.app = f"androidpublisher/v3/applications/{package}"
        self.token = token

    def open(self, method, path, data=None, kind="application/json"):
        headers = {"Authorization": f"Bearer {self.token}", "Content-Type": kind}
        # An empty body has a length, which a POST needs.
        if data is None and method == "POST":
            data = b""
        for attempt in range(5):
            request = urllib.request.Request(f"{API}/{path}", data=data, headers=headers, method=method)
            try:
                return urllib.request.urlopen(request, timeout=600)
            except urllib.error.HTTPError as error:
                text = error.read().decode(errors="replace")
                if error.code in (429, 500, 502, 503) and attempt < 4:
                    time.sleep(POLL * (attempt + 1))
                    continue
                try:
                    text = json.loads(text)["error"]["message"]
                except (ValueError, KeyError, TypeError):
                    pass
                raise Refused(error.code, text) from None

    def call(self, method, path, body=None):
        data = None if body is None else json.dumps(body).encode()
        with self.open(method, f"{self.app}/{path}", data) as answer:
            text = answer.read()
        return json.loads(text) if text else {}

    def upload(self, edit, bundle):
        with self.open("POST", f"upload/{self.app}/edits/{edit}/bundles?uploadType=media",
                       bundle, "application/octet-stream") as answer:
            return json.loads(answer.read())


def draft(play, version, bundle, may_review):
    """Leaves the bundle as a draft on the track; its version code."""
    edit = play.call("POST", "edits", {})["id"]
    try:
        # A run after a failure finds the bundle there already.
        digest = hashlib.sha256(bundle).hexdigest()
        there = play.call("GET", f"edits/{edit}/bundles").get("bundles", [])
        code = next((one["versionCode"] for one in there if one.get("sha256") == digest), None)
        if code is None:
            code = play.upload(edit, bundle)["versionCode"]
            print(f"Uploaded version code {code}")
        else:
            print(f"Google Play has this bundle already, as version code {code}")

        track = play.call("GET", f"edits/{edit}/tracks/{TRACK}")
        kept = track.get("releases", [])
        having = [one for one in kept if str(code) in one.get("versionCodes", [])]
        if having:
            print(f"It is on the {TRACK} track, as {having[0]['status']}")
            play.call("DELETE", f"edits/{edit}")
            return code
        # An older draft gives way; what people have stays.
        kept = [one for one in kept if one.get("status") != "draft"]
        kept.append({"name": version, "versionCodes": [str(code)], "status": "draft"})
        play.call("PUT", f"edits/{edit}/tracks/{TRACK}", {"track": TRACK, "releases": kept})
        # Left unsaid, a commit takes back a review under way and sends all
        # changes again.
        commit = f"edits/{edit}:commit?changesInReviewBehavior=ERROR_IF_IN_REVIEW"
        try:
            play.call("POST", f"{commit}&changesNotSentForReview=true")
        except Refused as error:
            # Google Play can refuse to hold changes. Without the hold, others
            # waiting in the Play Console could go for review as well.
            if "changesNotSentForReview" not in str(error):
                raise
            if not may_review:
                raise Refused(error.code, f"{error.message}\nNothing was changed, as this could have gone "
                              "for review. Make the draft by hand in the Play Console, or run this with "
                              "--may-review once the owner approves") from None
            play.call("POST", commit)
    except Refused:
        # Nothing of it stays.
        try:
            play.call("DELETE", f"edits/{edit}")
        except Refused:
            pass
        raise
    print(f"{version} is a draft on the {TRACK} track, to be released in the Play Console")
    return code


def fetch(play, code, path):
    """Saves the universal APK Google made of the bundle."""
    until = time.monotonic() + READY_TIMEOUT
    while True:
        try:
            made = play.call("GET", f"generatedApks/{code}").get("generatedApks", [])
        except Refused as error:
            if error.code != 404:
                raise
            made = []
        found = [one["generatedUniversalApk"]["downloadId"] for one in made if "generatedUniversalApk" in one]
        if found:
            break
        if time.monotonic() > until:
            fail(f"Google Play made no universal APK of version code {code}")
        time.sleep(POLL)
    with play.open("GET", f"{play.app}/generatedApks/{code}/downloads/{found[0]}:download?alt=media") as answer:
        apk = answer.read()
    if apk[:2] != b"PK":
        fail("what Google Play sent is not an APK")
    with open(path, "wb") as out:
        out.write(apk)
    print(f"Saved {path}, {len(apk)} bytes")


def main():
    parser = argparse.ArgumentParser(usage=__doc__)
    parser.add_argument("package")
    parser.add_argument("version")
    parser.add_argument("bundle")
    parser.add_argument("apk")
    parser.add_argument("--submit", action="store_true")
    parser.add_argument("--may-review", action="store_true")
    options = parser.parse_args()
    play = Play(options.package, os.environ.get("PLAY_TOKEN") or fail("PLAY_TOKEN is not set"))
    try:
        if not options.submit:
            edit = play.call("POST", "edits", {})["id"]
            print(json.dumps(play.call("GET", f"edits/{edit}/tracks"), indent=2))
            play.call("DELETE", f"edits/{edit}")
            return
        with open(options.bundle, "rb") as file:
            bundle = file.read()
        fetch(play, draft(play, options.version, bundle, options.may_review), options.apk)
    except Refused as error:
        fail(str(error))


if __name__ == "__main__":
    main()
