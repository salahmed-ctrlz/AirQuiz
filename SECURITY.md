# Security

Please report vulnerabilities privately through [GitHub's security advisories](https://github.com/salahmed-ctrlz/AirQuiz/security/advisories/new), not in a public issue. Only the latest release gets fixes.

What AirQuiz protects against, and what it does not:

- Participants cannot reach teacher functions, other people's papers, or correct answers before results are released.
- On a local network, traffic is plain HTTP. Someone who can intercept that network can read it. Host AirQuiz behind HTTPS if that matters.
- People identify themselves by name. AirQuiz asks the teacher before letting a known name in from a new device, but it cannot verify who is holding a phone.
