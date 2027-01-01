# config-cosign

Cosign key pair for signing OCI container images built by vm-builder.

## Files

- `cosign.pub`:
   public key (committed,
   used for verification)
- `cosign.key`:
   private key (ignored by the root `.gitignore` rule `cosign.key`,
   empty passphrase)

## Regenerating the key pair

```bash
cd package/config/cosign
env COSIGN_PASSWORD="" cosign generate-key-pair --output-key-prefix cosign
```

## Signing an image

```bash
env COSIGN_PASSWORD="" cosign sign --key package/config/cosign/cosign.key IMAGE_REF
```

## Verifying an image

```bash
cosign verify --key package/config/cosign/cosign.pub IMAGE_REF
```
