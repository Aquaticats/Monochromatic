/**
 The part of the built testing seam `ci-push-checks-testing.ts` that covers the rules workflow files are held to: which jobs
 may write, and what zizmor finds.

 @module
 */

export {
  ALLOWED_PULL_REQUEST_WRITE_WORKFLOW,
  checkWorkflowPermissions,
  isWorkflowPermissionsPath,
  readWorkflowTextOf,
  type WorkflowTextReader,
  type PermissionsSpec,
  type WorkflowFileLister,
  type WorkflowFileReader,
  type WorkflowPermissionViolation,
  WORKFLOW_PERMISSIONS_DECISION,
  workflowPermissionViolationLineOf,
  workflowPermissionLinesOf,
  workflowPermissionViolationLinesOf,
  workflowPermissionViolationsOf,
} from './ci-push-checks-workflow-permissions.ts';
export {
  checkWorkflowSecurity,
  WORKFLOW_SECURITY_ARGUMENTS,
  WORKFLOW_SECURITY_FOLDER,
  WORKFLOW_SECURITY_PROGRAM,
  type WorkflowSecurityRunner,
} from './ci-push-checks-workflow-security.ts';
