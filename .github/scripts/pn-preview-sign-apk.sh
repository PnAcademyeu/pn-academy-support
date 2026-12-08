#!/usr/bin/env bash
# PN Academy Support: sign APKs with a throwaway key when no release key is configured,
# so preview builds can be installed for testing. Each run makes a new key, so a preview
# build cannot be updated in place by the next one; configure ANDROID_SIGNING_KEY for that.
set -euo pipefail

dir="${1:?apk directory}"
bt="$(ls -d /usr/local/lib/android/sdk/build-tools/* | sort -V | tail -n 1)"
pw="$(openssl rand -hex 16)"
ks="$(mktemp -d)/preview.p12"

keytool -genkeypair -keystore "$ks" -storetype PKCS12 -alias preview \
  -keyalg RSA -keysize 2048 -validity 3650 \
  -storepass "$pw" -keypass "$pw" -dname "CN=PN Academy Support Preview" >/dev/null

shopt -s nullglob
for apk in "$dir"/*.apk; do
  "$bt/zipalign" -f -p 4 "$apk" "$apk.aligned"
  "$bt/apksigner" sign --ks "$ks" --ks-pass "pass:$pw" --out "$apk" "$apk.aligned"
  rm -f "$apk.aligned" "$apk.idsig"
  "$bt/apksigner" verify "$apk"
  echo "preview-signed: $apk"
done
rm -f "$ks"
