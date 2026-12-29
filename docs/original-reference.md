# Original upstream realtime mathematical reference (not a Rust parity claim)

MIT baseline upstream v1.5.0 commit 96d3ba0cdf69181f7e100f278c1098d9a8d170eb.
Independent C++ reference actually executed, with original rig headers and mathematical rendering command sink.
Default .39: 19,672/19,672 reference frames, no missing/nonfinite/invalid SDF or command stream structure, 90.33s, 18,314,236,540 bytes streamed, 357,400,422 command scalars.
Aggregate SHA-256: baaee61616c7ab9c3a19b0e0bbed7f1535fe330c0bd7804c21e56c2a47ae4253.
Four scale stratified (.275,.39,.58,1.8): 3,304/3,304, 34.53 s, 4,126,799,404 bytes, 18,594,448 commands, maximum 46,592 SDF cells/164 surfaces, 762 images, save and restore pairs 13,632.
Aggregate SHA-256: 6255eba9b92bc28448129fb9395a89a9b9f0d5f602a5c38f0f746adad905cd7c.
Order is each job header key + raw stream sha256.
Native command sink fixture: actual C++ and Rust output 948 bytes identical.
SHA-256 84c9a0601c4c5724ea1606aee9d9689898a2b2f2a2643d9779ef7f8f3bc3d61a.
Windows Direct2D backend cross-check and Windows-target test linking passed; actual test program not run on Windows.
These are reference test and submodule results, NOT complete realtime renderer parity.
