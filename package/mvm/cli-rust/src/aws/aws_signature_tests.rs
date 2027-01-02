use crate::aws::aws_requests::aws_signature::{
    SignedRequest,
    SigningInput,
    sign_request,
};
use std::path::PathBuf;
use std::process::Command;

#[test]
fn signs_amazons_published_iam_example_to_its_documented_signature() {
    let signed: SignedRequest = sign_request(&SigningInput {
        method: "GET",
        path: "/",
        query: "Action=ListUsers&Version=2010-05-08",
        headers: &[
            (String::from("host"), String::from("iam.amazonaws.com")),
            (
                String::from("content-type"),
                String::from("application/x-www-form-urlencoded; charset=utf-8"),
            ),
        ],
        body: "",
        datetime: "20150830T123600Z",
        region: "us-east-1",
        service: "iam",
        access_key_id: "AKIDEXAMPLE",
        secret_access_key: "wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY",
    });
    // Published by Amazon at https://docs.aws.amazon.com/IAM/latest/UserGuide/create-signed-request.html,
    // "Example: Authorization header", read on 2026-12-31.
    assert_eq!(
        signed.authorization,
        "AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20150830/us-east-1/iam/aws4_request, SignedHeaders=content-type;host;x-amz-date, Signature=5d672d79c15b13162d9279b0855cfba6789a8edb4c82c400e06b5924a6f2b5d7",
    );
}

#[test]
fn signs_the_same_request_as_aws4fetch_for_the_same_moment() {
    let signed: SignedRequest = sign_request(&SigningInput {
        method: "POST",
        path: "/",
        query: "",
        headers: &[
            (
                String::from("host"),
                String::from("ec2.us-east-1.amazonaws.com"),
            ),
            (
                String::from("x-amz-security-token"),
                String::from("made-up-session-token"),
            ),
        ],
        body: "Action=DescribeRegions&Version=2016-11-15",
        datetime: "20260101T000000Z",
        region: "us-east-1",
        service: "ec2",
        access_key_id: "made-up-access-key-id",
        secret_access_key: "made-up-secret-key",
    });
    let script: &str = r#"
import { join } from "node:path";
import { pathToFileURL } from "node:url";
const { AwsV4Signer } = await import(
  pathToFileURL(join(process.env.MVM_CLI_DIR, "node_modules/aws4fetch/dist/aws4fetch.esm.mjs")).href,
);
const signed = await new AwsV4Signer({
  accessKeyId: "made-up-access-key-id",
  secretAccessKey: "made-up-secret-key",
  sessionToken: "made-up-session-token",
  service: "ec2",
  region: "us-east-1",
  url: "https://ec2.us-east-1.amazonaws.com/",
  method: "POST",
  body: "Action=DescribeRegions&Version=2016-11-15",
  headers: { "content-type": "application/x-www-form-urlencoded; charset=utf-8" },
  datetime: "20260101T000000Z",
}).sign();
console.log(signed.headers.get("authorization"));
"#;
    let cli_dir: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../cli");
    let output = Command::new("node")
        .env("MVM_CLI_DIR", cli_dir.as_path())
        .args(["--input-type=module", "--eval", script])
        .output()
        .expect("node must start");
    assert!(
        output.status.success(),
        "node must sign the request: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let expected: String = String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .to_owned();
    assert_eq!(signed.authorization, expected);
}
