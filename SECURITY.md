# Security policy

## Reporting a vulnerability

Report suspected security vulnerabilities privately via GitHub's
[Private vulnerability reporting](https://github.com/Aquaticat/Monochromatic/security/advisories/new)
form.
 Do not open a public issue.

Include in the report:

- A description of the vulnerability and its impact
- Steps to reproduce,
   or a proof of concept
- The affected package(s) and version(s)
- Your assessment of severity,
   if any

A response acknowledging the report can be expected within 14 days.

## Supported versions

Only the `main` branch receives security fixes.
 There are no
maintained release branches.

## Scope

In scope:

- Code in this repository (`package/`,
   root configs,
   workflows)
- Build,
   test,
   and CI tooling shipped from this repository

Out of scope:

- Vulnerabilities in third-party dependencies (report to the upstream project)
- Issues that require physical access to the developer's machine
- Social engineering of maintainers
- Packages' intended functionalities.

## Security status

I ([@Aquaticat](https://github.com/Aquaticat)) have no formal training in software security,
rely on AI assistance in software development,
and am not eligible for AI providers' security verification programs.

My ability to systematically identify,
assess,
and remediate security vulnerabilities is therefore limited.
Users should not assume that the software in this repository has undergone a comprehensive security review or an independent security audit.

As closed-source AI providers increasingly restrict access to security-related capabilities and open-source AI models are increasingly released with such capabilities removed,
I expect the gap between AI-assisted software development and AI-assisted security assessment to widen.
While general AI capabilities continue to improve,
the ability of individual developers to prevent,
identify,
and remediate vulnerabilities may not improve at a comparable rate.

I believe this imbalance will lead to progressively less secure software,
both in my own repositories and across the wider ecosystem of AI-assisted software development.

Mitigating this risk would require acquiring sufficient security expertise independently or obtaining regular professional security assessments,
both of which are currently beyond my financial means.

Users should account for these limitations when evaluating software from any of my repositories and consider whether similar limitations apply to other AI-assisted software projects,
particularly when adopting software for production or security-sensitive use cases.
The absence of known or reported vulnerabilities should not be interpreted as an assurance of security.
