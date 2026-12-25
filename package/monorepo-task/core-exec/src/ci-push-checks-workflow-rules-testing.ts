/**
 The part of the built testing seam `ci-push-checks-testing.ts` that covers the rules workflow files are held to: which jobs
 may write, what zizmor finds, and that `apt-get update` asks only Ubuntu's own package lists.

 @module
 */

export {
  APT_GET_UPDATE_FOR_UBUNTU_PACKAGE_LISTS_COMMAND,
  APT_GET_UPDATE_RETRIES,
  aptGetUpdateArgumentsForUbuntuPackageLists,
  UBUNTU_PACKAGE_LISTS_FILE,
} from './apt-get-update-arguments-for-ubuntu-package-lists.ts';
export {
  isWorkflowAptUpdatePath,
  WORKFLOW_APT_GET_UPDATE_RECORD,
  workflowAptUpdateLinesOf,
  workflowAptUpdateViolationLineOf,
  workflowAptUpdateViolationLinesOf,
  workflowAptUpdateViolationsOf,
  type WorkflowAptUpdateViolation,
} from './ci-push-checks-workflow-apt-get-update.ts';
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
