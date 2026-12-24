# Deploy and release workflows

- Brought the build, deploy and release workflows from `main` to the Rust version.
- One workflow now tests, builds and deploys `dev` to its own Dokploy apps. It's skipped until the variable `DEV_API_URL` is set.
- Unlike on `main`, failing tests stop the deployment, and a deployment that Dokploy refuses is reported as failed.
- Actions from outside GitHub are pinned to exact commits.
- Releases no longer include program files, because LSCS Core runs from its images.
- Left out the old Coolify workflows, which were already archived.
