//! What:
//!  The typed definition of one product's mutation campaign and the records its hooks exchange.
//! Why:
//!  Every product supplies its names,
//!  limits,
//!  command and hooks through one value,
//!  and the shared runner never hardcodes a product's names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import type { CampaignDefinition, ManifestFacts, BeforeBuildContext } from './campaign-definition.ts';
//! ```

/// What:
///  `JsObject` and `JsValue` build a manifest record with JavaScript key order.
/// Why:
///  The manifest hook's value is written with `evidenceJson`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Manifest = unknown;
/// ```
use crate::campaign_record_json::{
    JsObject,
    JsValue,
};
/// What:
///  `CampaignPasses` names one-pass or two-pass mode and writes its recorded number.
/// Why:
///  The manifest records pass 1 or 2 while the identity file records only two-pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Pass = 1 | 2;
/// ```
use crate::campaign_record_passes::CampaignPasses;
/// What:
///  `ContainerLimits` holds the memory,
///  CPU and process bounds copied into the campaign definition.
/// Why:
///  The definition carries the same limits the container argument builder uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ContainerLimits } from './container-limits.ts';
/// ```
use crate::container_options_limits::ContainerLimits;
/// What:
///  `Future` is Rust's asynchronous value that yields one output when polled to completion.
///       Its siblings are a synchronous value and a `Result`;
///  a future may await I/O before yielding.
/// Why:
///  Campaign hooks are asynchronous and stored behind a shared trait object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Future<T> = Promise<T>;
/// ```
use std::future::Future;
/// What:
///  `Pin` pins a boxed future so polling never moves it.
///       Its sibling an unpinned `Box<dyn Future>` cannot be polled safely after ownership moves.
/// Why:
///  A pinned boxed future can be returned from a trait method without naming its concrete type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Promise holds its own state safely.
/// ```
use std::pin::Pin;
/// What:
///  `Arc` shares one hook object across the campaign definition and its passes.
///       Its siblings `Box` owns one reference only and `Rc` is not thread-safe.
/// Why:
///  The runner and records borrow the hook object while the definition stays alive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // object references are shared.
/// ```
use std::sync::Arc;

/// What:
///  `BoxFuture` names one pinned boxed future with a lifetime and a Send bound.
///       Its sibling `impl Future` is sized and cannot be a trait object;
///  the boxed form is what a shared hook trait can return.
/// Why:
///  Async hook methods return futures without each caller naming the concrete future type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BoxFuture<T> = Promise<T>;
/// ```
pub type BoxFuture<'future, Output> = Pin<Box<dyn Future<Output = Output> + Send + 'future>>;

/// What:
///  `ManifestFacts` holds the facts a finished set-up records in `manifest.json`.
///       Every text field owns its `String` (sibling `&str` cannot outlive the build),
///  and `pass` is an enum because only pass one or two exists.
/// Why:
///  A product's manifest hook receives these facts and returns the record written as evidence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ManifestFacts = {
///   readonly baseImage: string;
///   readonly campaignImage: string;
///   readonly toolSha256: string;
///   readonly container: string;
///   readonly command: readonly string[];
///   readonly baselineProof?: string;
///   readonly pass?: 1 | 2;
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestFacts {
    /// Full content-addressed ID of the tested image.
    pub base_image: String,
    /// Full content-addressed ID of the built campaign image.
    pub campaign_image: String,
    /// SHA-256 digest of the cargo-mutants executable.
    pub tool_sha256: String,
    /// Full container ID that ran the attempt.
    pub container: String,
    /// Command the container runs,
    /// including `--baseline skip` when skipped.
    pub command: Vec<String>,
    /// Product proof that the tested image passed the whole suite,
    /// when the baseline was skipped.
    pub baseline_proof: Option<String>,
    /// Pass this manifest describes in a two-pass campaign,
    /// or `None` in a one-pass campaign.
    pub pass: Option<CampaignPasses>,
}

/// What:
///  `impl ManifestFacts` renders the facts as the ordered JSON record a manifest hook returns.
/// Why:
///  The fixture manifest hook returns its facts unchanged,
///  so the written manifest keeps these field names and omission rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { baseImage, campaignImage, toolSha256, container, command, ...(baselineProof === undefined ? {} : { baselineProof }), ...(pass === undefined ? {} : { pass }) }
/// ```
impl ManifestFacts {
    /// What:
    ///  `to_js_value(&self) -> JsValue` builds the manifest JSON object with fields in type order.
    ///       `&self` borrows the facts and the returned value owns its tree.
    /// Why:
    ///  Evidence JSON key order must match the TypeScript writer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return { baseImage: this.baseImage, ... };
    /// ```
    pub fn to_js_value(&self) -> JsValue {
        // What: Create an insertion-ordered object for the manifest.
        // Why:  The evidence writer preserves the field order it receives.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const record = {};
        // ```
        let mut record: JsObject = JsObject::new();
        record.set(String::from("baseImage"), JsValue::string(&self.base_image));
        record.set(
            String::from("campaignImage"),
            JsValue::string(&self.campaign_image),
        );
        record.set(
            String::from("toolSha256"),
            JsValue::string(&self.tool_sha256),
        );
        record.set(String::from("container"), JsValue::string(&self.container));
        record.set(String::from("command"), JsValue::strings(&self.command));
        // What: Add the baseline proof only when the baseline was skipped.
        // Why:  A manifest without a proof omits the field as TypeScript does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (baselineProof !== undefined) record.baselineProof = baselineProof;
        // ```
        if let Some(baseline_proof) = &self.baseline_proof {
            record.set(
                String::from("baselineProof"),
                JsValue::string(baseline_proof),
            );
        }
        // What: Add the pass number only in a two-pass campaign.
        // Why:  A one-pass manifest writes no pass field.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (pass !== undefined) record.pass = pass;
        // ```
        if let Some(pass) = self.pass {
            // What: Convert the pass enum to the recorded number one or two.
            // Why:  The manifest records `1` for pass one and `2` for pass two.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // pass === 2 ? 2 : 1
            // ```
            let number: i64 = match pass {
                CampaignPasses::One => 1,
                CampaignPasses::Two => 2,
            };
            record.set(String::from("pass"), JsValue::number_from_integer(number));
        }
        // What: Return the completed ordered JSON object.
        // Why:  The caller writes it with the evidence JSON writer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return record;
        // ```
        return JsValue::object(record);
    }
}

/// What:
///  `BeforeBuildContext` is the context a product's hook receives before the campaign image build.
///       Owned `String` and `Vec<String>` fields survive the hook call (sibling borrowed slices would tie them to the caller),
///  and `scored_mutants` is `usize` because it counts list entries.
/// Why:
///  A product may prepare files or check its controls before the image layers cargo-mutants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BeforeBuildContext = {
///   readonly baseImage: string;
///   readonly containerArguments: readonly string[];
///   readonly contextPath: string;
///   readonly evidence: string;
///   readonly scoredMutants: number;
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BeforeBuildContext {
    /// Full content-addressed ID of the tested image.
    pub base_image: String,
    /// Podman arguments that bound a container without init or network.
    pub container_arguments: Vec<String>,
    /// Throwaway build context directory.
    pub context_path: String,
    /// Campaign evidence directory.
    pub evidence: String,
    /// Mutants earlier attempts scored,
    /// zero on the first attempt.
    pub scored_mutants: usize,
}

/// What:
///  `CampaignHooks` is the async hook boundary of a product's campaign.
///       Its methods return `BoxFuture` (sibling synchronous closures cannot await I/O),
///  and `manifest` is synchronous because it only builds a value.
/// Why:
///  The shared runner calls these hooks without knowing the product.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CampaignHooks = {
///   baselineProof?: (context: { baseImage: string }) => Promise<readonly string[]>;
///   beforeBuild?: (context: BeforeBuildContext) => Promise<void>;
///   manifest: (facts: ManifestFacts) => unknown;
///   afterReport?: (evidence: string) => Promise<void>;
/// };
/// ```
pub trait CampaignHooks: Send + Sync {
    /// Ask for proof that the tested image already passed the whole suite.
    fn baseline_proof<'future>(
        &'future self,
        base_image: &'future str,
    ) -> BoxFuture<'future, Vec<String>>;
    /// Run product work after the tested image is known and before the build.
    fn before_build<'future>(
        &'future self,
        context: &'future BeforeBuildContext,
    ) -> BoxFuture<'future, Result<(), String>>;
    /// Build the manifest record written as `manifest.json`.
    fn manifest(
        &self,
        facts: &ManifestFacts,
    ) -> JsValue;
    /// Run product checks on the evidence directory after a passing campaign.
    fn after_report<'future>(
        &'future self,
        evidence: &'future str,
    ) -> BoxFuture<'future, Result<(), String>>;
}

/// What:
///  `PassOneDefinition` holds the filtered command pass one of a two-pass campaign runs.
/// Why:
///  The product supplies a nextest filterset command without building a second campaign definition.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PassOneDefinition = { readonly command: readonly string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PassOneDefinition {
    /// Pass-one command with its test selection added.
    pub command: Vec<String>,
}

/// What:
///  `CampaignDefinition` holds everything that makes a product's campaign its own.
///       Owned fields survive the run (sibling borrowed paths would tie them to the caller),
///  and `hooks` holds one shared optional hook object because a product may supply none.
/// Why:
///  The shared runner and passes read the product's names,
///  limits,
///  command and hooks from this one typed value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CampaignDefinition = {
///   testImage: string; mutationImage: string; testImageHint: string;
///   scratchBase: string; contextPrefix: string; evidenceRoot: string; evidencePrefix: string;
///   limits: ContainerLimits; containerReport: string; command: readonly string[];
///   passOne?: { command: readonly string[] }; keyParts?: readonly string[];
///   baselineProof?: ...; beforeBuild?: ...; manifest: ...; afterReport?: ...;
/// };
/// ```
pub struct CampaignDefinition {
    /// Tag of the already tested image the campaign layers over.
    pub test_image: String,
    /// Tag given to the campaign image.
    pub mutation_image: String,
    /// Text appended when the tested image does not resolve.
    pub test_image_hint: String,
    /// Directory under which the throwaway build context is created.
    pub scratch_base: String,
    /// Name prefix of the build-context directory.
    pub context_prefix: String,
    /// Directory that keeps the evidence of every campaign.
    pub evidence_root: String,
    /// Name prefix of this campaign's evidence directory.
    pub evidence_prefix: String,
    /// Container memory,
    /// CPU and process limits.
    pub limits: ContainerLimits,
    /// Report directory inside the container.
    pub container_report: String,
    /// Campaign command with its baseline run.
    pub command: Vec<String>,
    /// Pass 1 of a two-pass campaign,
    /// absent for a one-pass campaign.
    pub pass_one: Option<PassOneDefinition>,
    /// Product conditions that join the image and command in the evidence key.
    pub key_parts: Vec<String>,
    /// Async product hooks;
    /// absent for a product that supplies none.
    pub hooks: Option<Arc<dyn CampaignHooks>>,
}
