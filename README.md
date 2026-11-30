# Cyber Rust CI/CD - DevSecOps Educational Project (Master 1)

This project is an educational resource tailored for a **Master 1 Cybersecurity course on CI/CD & DevSecOps**. It demonstrates a complete and hardened continuous integration / continuous deployment pipeline for a **Rust** application targeting **Docker Hub** via **GitHub Actions**.

---

## 🎯 Educational Objectives

1. **Shift-Left Security**: Embed security checks as early as the first commit.
2. **Quality Gates**: Automated code formatting, code linting, and Dockerfile linting.
3. **Automated Testing**: Systematic unit testing.
4. **SAST & SCA**: Static application security testing and dependency vulnerability scanning.
5. **Container Security & Hardening**: Multi-stage build with static linking and Google Distroless runtime (`nonroot`), paired with container vulnerability scanning.
6. **Secure Release**: Secret management and automatic image tagging.

---

## 🏗️ Project Structure

```text
.
├── .github/
│   └── workflows/
│       └── ci-cd.yml          # Full GitHub Actions DevSecOps pipeline
├── src/
│   └── main.rs               # Rust code + unit tests
├── .dockerignore              # Build context exclusions
├── .gitignore                 # Git ignore rules
├── Cargo.toml                 # Rust package manifest
├── Dockerfile                 # Hardened multi-stage build (Distroless non-root)
└── README.md                  # Documentation and student guide
```

---

## 🛡️ DevSecOps Pipeline Breakdown (`.github/workflows/ci-cd.yml`)

The pipeline uses modular jobs leveraging community standard actions:

| Step / Job | Tool / Action | Purpose (Dev & Security) |
| --- | --- | --- |
| **1. Code Linting** | `cargo fmt` & `cargo clippy` (`dtolnay/rust-toolchain`) | Code quality, detecting anti-patterns and potential bugs. |
| **2. Dockerfile Linting** | Hadolint (`hadolint/hadolint-action`) | Enforcing Dockerfile best practices (layers, security flags, users). |
| **3. Unit Tests** | `cargo test` | Functional code verification. |
| **4. SAST & SCA** | `cargo-audit` (`rustsec/audit-check`) + Semgrep (`returntocorp/semgrep-action`) | Known CVE detection in Rust crates (RustSec) & static code analysis (secrets, logic flaws). |
| **5. Container Scan** | Trivy (`aquasecurity/trivy-action`) | Vulnerability scanning (CVE) on OS packages and static binary. Blocks on `CRITICAL` or `HIGH`. |
| **6. Build & Push** | `docker/build-push-action` | Publishing to Docker Hub with dual tags (`latest` and short commit SHA). Runs only on `main`. |

---

## ⚙️ Student Setup (GitHub Secrets)

To enable the final Docker Hub push job, students must configure two repository secrets:

1. Navigate to **Settings** > **Secrets and variables** > **Actions** > **New repository secret**.
2. Define:
   - `DOCKERHUB_USERNAME`: Their Docker Hub username.
   - `DOCKERHUB_TOKEN`: A Personal Access Token generated on Docker Hub (*Account Settings > Personal access tokens*).

---

## 🚀 Quick Start Guide

### 1. Local Testing

```bash
# Code formatting and linting
cargo fmt -- --check
cargo clippy -- -D warnings

# Run unit tests
cargo test

# Build and run locally
cargo run
```

### 2. Local Docker Build & Test

```bash
docker build -t cyber-rust-cicd:local .
docker run --rm cyber-rust-cicd:local
```

### 3. Push to GitHub

```bash
git remote add origin https://github.com/<your-username-or-org>/<repo-name>.git
git push -u origin main
```
