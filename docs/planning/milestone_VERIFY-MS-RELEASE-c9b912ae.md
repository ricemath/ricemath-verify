# Milestone VERIFY-MS-RELEASE-c9b912ae: Release: the next version

- VERIFY-CSHARP-1-BINDING-TESTS-AND-PAGE | verify: C# binding in csharp/ over the C library, with replay tests and the user page | 969db4a0a75e7f972b2b0dc35fa0e512b33a55a1
  - VERIFY-JAVA-2-JAR-WITH-LIBRARIES-AND-MAVEN-WORKFLOW | verify: Java jar with the C library for each platform, and the Maven Central workflow | 182acb172eb176f8eaf3b54b7c3848c4ee851f71
    - VERIFY-JAVA-1-BINDING-TESTS-AND-PAGE | verify: Java binding in java/ over the C library, with replay tests and the user page | ddd155dddb8bbe067708ac18fb51f28986d86300
    - VERIFY-PLATFORM-TEMPLATE | ricemath-verify: own platform workflows for Linux, macOS, Windows (Intel and ARM) and Python wheels, from the template | 00b693351baec1f660ddb56cb8862519371db647
- VERIFY-CSHARP-2-NUGET-PACKAGE-AND-WORKFLOW | verify: NuGet package with the C library for each platform, and its publish workflow | 2c5a0bc05317bbb864cf354825264219bc66cb8d
- VERIFY-DOCS-APPROACHABLE-PAGE-LINKS-HOVER-PICTURES | ricemath-verify: approachable docs page: bullet overview, Wikipedia links, hover definitions, drawings, and More detail and How it fits for every function | none (closed without a recorded merge)
  - VERIFY-DOCS-APPROACHABLE-PAGE-LINKS-HOVER-PICTURES-1 | Make the library overview approachable and map its function groups | 74e346d2996cac687f62f526b6e71cd377a2c39b
  - VERIFY-DOCS-APPROACHABLE-PAGE-LINKS-HOVER-PICTURES-2 | Explain every function's details and place in the library | 578ca7630e357d32d5505c6365236aaf4ef0f9e7
  - VERIFY-DOCS-APPROACHABLE-PAGE-LINKS-HOVER-PICTURES-3 | Make public rustdoc approachable and validate the complete documentation | 17f0aaefe8d335e433394859f6902a53e23e14eb
