# Credits

Content in this repository taken from other projects, under their licences. Each entry names the source, its licence
and copyright holder, what was taken, and the commit or day it was read. A fact cited on its own is credited where
it is used, in its `sources`. The rule is in [CONTRIBUTING.md](CONTRIBUTING.md#sources-and-dates).

## AlexsJones/llmfit

- Licence: MIT, Copyright (c) 2026 Alex Jones
- Taken: figures. Eleven rows of `results/priors.yaml` are this project's arithmetic over the benchmark files people
  shared there (its folder `data/community`). No file and no row of it is copied.
- Read: 26450cccaf3a3f14b1822875f2473847a744a718 on 2026-11-19

## ashhart/TensorFold

- Licence: Apache-2.0, Copyright 2026 TensorFold contributors
- Taken: facts and figures. The default memory reserve on a GB10, the temperature bands that pause a prompt, and what
  a lower GPU clock costs and saves. Speeds of this engine, and of vLLM beside it, on one and two GB10 and on RTX PRO
  6000 and RTX 3090 cards (`results/published/nvidia/`). Which model families it serves (`guides/next-model-*.md`).
  Speeds of one model on four Apple chips, with and without its drafter (`results/published/apple/`), behind four rows
  of `results/priors.yaml`, and the machines each build was run on (`fixes/tensorfold-build-not-checked-here.md`).
- Read: 548819cc81b3e4e21036cfe4a079ff9ac4510efd, 3e3d9bc319dc8fec2c212498c91d1d7c138ac4fd,
  2a674b552498739e783a31c2573fc9ccf4d8cc0d and 4781e2836f6fe6b01ac423480585fc4cad151317 on 2026-12-13

## ayayalar/Qwen3.8-27B-NVFP4-TurboQuant

- Licence: MIT, Copyright (c) 2026 Arif Yayalar
- Taken: figures. Measured speeds and memory of Qwen3.8-27B NVFP4 on one RTX 5090 with vLLM, with and without
  drafting, by prompt length (`results/published/`).
- Read: f59f833c37443c18fd58c1c1abb9af080b638f34 on 2026-12-13

## blaesus/dsgx10

- Licence: MIT, Copyright (c) 2026 Andy Shu
- Taken: figures. Two engines on the same four machines (`results/published/nvidia/`).
- Read: a92b8f44046f4435c3c29c07fbc39e6e4b157080 on 2026-12-13

## chalko/colt-results

- Licence: Apache-2.0, Copyright 2026 Nick Chalko / Suitcase AI
- Taken: figures. Measured speeds of Llama-3.3-Nemotron-Super-49B-v1.5 FP8 on one GB10 with vLLM, 1 to 10 requests by
  context length (`results/published/`).
- Read: 1f2546f3765a3479b517f5d68a216a6e5d27ea26 on 2026-12-13

## christopherowen/spark-ds41f

- Licence: Apache-2.0 (the repository names no copyright holder)
- Taken: facts and figures. The limits of a memory guard during a start and while serving, a GPU clock that stays low,
  the kernel option linked machines need, and how fast one build reads filler and source code. Measured speeds and
  cache sizes of DeepSeek-V4.1-Flash-1017 on one to eight GB10 with a patched vLLM (`results/published/`).
- Read: 84f5a6092ffbad80125a11b8dd3639eaa3de914f on 2026-12-13

## eugr/llama-benchy

- Licence: MIT, Copyright (c) 2026 Eugene Rakhmatulin
- Taken: method. What keeps a prompt out of the server's cache, what a first-token time includes, and how a context
  read beforehand is measured apart (`guides/measuring-speed.md`).
- Read: e9be344578cec17745066b220798b80a0d2686d3 on 2026-12-13

## eugr/spark-vllm-docker

- Licence: MIT, Copyright (c) 2026 Eugene Rakhmatulin
- Taken: facts. A driver branch that stops while CUDA graphs are captured, and a lower GPU clock against switching
  off.
- Read: cac2c3a92d1f2077976f5f7dfe9b4d97becb9337 on 2026-12-13

## flashinfer-ai/flashinfer

- Licence: Apache-2.0, Copyright 2025-2026 NVIDIA and 2023-2026 FlashInfer community
- Taken: one fact. The variable that limits how many compilers a start runs at once.
- Read: 77039051b0be921788dc2784ec41423b558878ec on 2026-12-13

## FujitsuPolycom/sparkring

- Licence: Apache-2.0, Copyright 2026 SparkRing contributors. Its NOTICE names parts of NVIDIA NCCL and of Local
  Inference Lab's projects; none of that is taken.
- Taken: figures. Speeds of five model families on two and on four machines (`results/published/nvidia/`).
- Read: 007e8f31540465b36fca2c198ce043cb1b9a9c77 on 2026-12-13

## hiceron/spark-nvfp4-lab

- Licence: MIT, Copyright (c) 2026 Dawid (Hiceron)
- Taken: facts and figures. How starts on a GB10 fail, what was free just before, and speed by kind of text. Measured
  speeds of Qwen3.6-35B-A3B and Qwen3.6-27B NVFP4 on one GB10 with vLLM (`results/published/`).
- Read: dbb2aafd4683db6d65194e4ba1448410246a865f on 2026-12-13

## john-rocky/apple-silicon-llm-bench

- Licence: MIT, Copyright (c) 2026 john-rocky and ios-llm-benchmark contributors
- Taken: figures. Measured speeds of open models on one Mac Studio (M4 Max) with MLX, llama.cpp, LiteRT-LM and Core AI
  (`results/published/`).
- Read: 8baba29616f42307ade6cc35fc97ebed3c252a8c on 2026-12-13

## lhl/strix-halo-testing

- Licence: Apache-2.0, the LICENSE file names no holder; the commits are by lhl
- Taken: figures. Measured speeds of open models on one Ryzen AI Max+ 395 (128 GB) with llama.cpp, Vulkan and ROCm
  (`results/published/`).
- Read: 5ee14b5b0ecfbd16b7fd0aa41a91581c32b33b61 on 2026-12-13

## MiaAI-Lab/DeepSeek-v4-Flash-DSpark-2x-DGX-Spark

- Licence: MIT, Copyright (c) 2026 Tony Deangelo
- Taken: figures. Speeds by prompt length and number of requests on two machines, and on three
  (`results/published/nvidia/`).
- Read: a8b4636710068fd30edb98e1365d567086cc208e on 2026-12-13

## MiaAI-Lab/DeepSeek-v4-Flash-One-DGX-Spark

- Licence: MIT, Copyright (c) 2026 MiaAI-Lab
- Taken: figures. Speeds and the cache size on one GB10 (`results/published/nvidia/`). The cache and the window a
  model of this family opens on one GB10 (`guides/next-model-deepseek-v4-flash.md`).
- Read: fdcd538fbf95fb15b2d6850db9613d22b2c889b8 on 2026-12-13

## MiaAI-Lab/DeepSeek-v4.1-Flash-1017-2x-DGX-Sparks

- Licence: Apache-2.0, Copyright 2026 MiaAI-Lab
- Taken: facts and figures. The memory two linked machines keep free, a machine that stopped with less, and a
  drafter's speed on repeated against natural text (`docs/memory-and-safety.md`, issue 92). Speeds of
  DeepSeek-V4.1-Flash-1017 on two machines with a GB10, and the memory it needs (`results/published/nvidia/`).
- Read: c7f2b85100f0a7b099c92a4e21825e30d93c9c51 on 2026-12-13

## MiaAI-Lab/DeepSeek-V4.1-Flash-1017-4x-DGX-Sparks-TensorFold

- Licence: Apache-2.0, Copyright 2026 MiaAI-Lab
- Taken: figures. Speeds of DeepSeek-V4.1-Flash-1017 on four machines with a GB10 (`results/published/nvidia/`).
- Read: 8ffa67d53ef15bab997399135f85e8b0910f30be on 2026-12-13

## MiaAI-Lab/GLM-5.2-NVFP4-AQLM-Triple-DGX-Sparks

- Licence: MIT, Copyright (c) 2026 Mia'a AI Lab
- Taken: figures. Two cache types and two ways to draft on three machines (`results/published/nvidia/`).
- Read: 5c85163ccb8d98d395880e71e2dbd03976a3f4ad on 2026-12-13

## MiaAI-Lab/GLM-5.3-DERISKED-Cyber-DGX-Sparks-TensorFold

- Licence: Apache-2.0, Copyright 2026 Mia's AI Lab (MiaAI-Lab)
- Taken: figures. Speeds of GLM-5.3 on four and on six machines with a GB10; two drafters compared
  (`results/published/nvidia/`).
- Read: 93bade753917196a6fe9c7125f28d4bc60b4e76a on 2026-12-13

## MiaAI-Lab/GLM-5.3-EXL3-3x-DGX-Sparks-TensorFold

- Licence: Apache-2.0, Copyright 2026 Mia's AI Lab (MiaAI-Lab)
- Taken: figures. Speeds of GLM-5.3 on three machines with a GB10, at two window sizes (`results/published/nvidia/`).
- Read: eb6414b488c3bc58605cad3dc96391c7584d6bec on 2026-12-13

## MiaAI-Lab/GLM-5.3-Flash-1210-DGX-Spark

- Licence: Apache-2.0, Copyright 2026 Mia's AI Lab (MiaAI-Lab)
- Taken: facts and figures. The memory one machine and two linked ones keep free, its guard, and what a lower GPU
  clock costs. Speeds of GLM-5.3-Flash on one and on two machines with a GB10, and the memory used
  (`results/published/nvidia/`). The size of the weights and the cache per token (`guides/next-model-glm-5-3.md`).
- Read: ccfc2be6681f76d3dcd9bc1e83865cccc8ec5a00 on 2026-12-13

## MiaAI-Lab/GLM-5.3-Flash-2x-RTX-PRO-6000-TensorFold

- Licence: Apache-2.0, Copyright 2026 Mia's AI Lab (MiaAI-Lab)
- Taken: figures. Speeds of GLM-5.3-Flash on two RTX PRO 6000 in one machine (`results/published/nvidia/`).
- Read: 61ef814d790a22f942bd030e36f8c38e72fa90b0 on 2026-12-13

## MiaAI-Lab/GLM-5.3-Flash-DGX-Sparks-1104

- Licence: Apache-2.0, Copyright 2026 Mia's AI Lab (MiaAI-Lab)
- Taken: figures. Speeds of GLM-5.3-Flash on two and on four machines with a GB10; three engines and three ways to
  draft compared (`results/published/nvidia/`).
- Read: 6c55c20da31a02d6d381a268fa42f8a9ebe0c5d2 on 2026-12-13

## MiaAI-Lab/GLM-5.3-Flash-EXL3-2x-DGX-Sparks-TensorFold

- Licence: Apache-2.0, Copyright 2026 MiaAI-Lab
- Taken: figures. Speeds of GLM-5.3-Flash on two and on three machines with a GB10, at 4 and at 8 requests
  (`results/published/nvidia/`).
- Read: 3906ac664bab3f2410ce03d8d941544a80da81a0 on 2026-12-13

## MiaAI-Lab/GLM-5.3-Flash-NVFP4-Dual-DGX-Spark

- Licence: MIT, Copyright (c) 2026 MiaAI-Lab
- Taken: figures. Speeds at 1 to 8 requests on two machines (`results/published/nvidia/`).
- Read: aed98a13ca75140d2691cc5c651ea5817d9a3e44 on 2026-12-13

## MiaAI-Lab/Inkling-2-Mini-DGX-Spark-TensorFold

- Licence: Apache-2.0, Copyright 2026 MiaAI-Lab
- Taken: figures. The memory kept free with eight parallel requests. Speeds of Inkling 2 Mini on one GB10 under two
  drafters, on one Windows laptop chip, and the memory used (`results/published/nvidia/`). The cache per token
  (`guides/next-model-inkling-2.md`).
- Read: fa47a7e065de169688586a31c24e97284dd3bedd on 2026-12-13

## MiaAI-Lab/Inkling-2-Mini-RTX-5090-TensorFold

- Licence: Apache-2.0, Copyright 2026 MiaAI-Lab
- Taken: figures. Speeds of Inkling 2 Mini on one RTX PRO 6000 held to about 31 GiB (`results/published/nvidia/`).
- Read: 23771656b7e89b01cdaa937fffe074fb4e22337a on 2026-12-13

## MiaAI-Lab/Inkling-2-Mini-RTX-PRO-6000-TensorFold

- Licence: Apache-2.0, Copyright 2026 MiaAI-Lab
- Taken: figures. Speeds of Inkling 2 Mini on one RTX PRO 6000 at 300 W and 600 W, under two drafters, and the memory
  used (`results/published/nvidia/`). The memory three long windows take (`guides/next-model-inkling-2.md`).
- Read: 43aa991e943862881d1c68549bb3be52c5966210 on 2026-12-13

## MiaAI-Lab/Muse-Glimmer-30B-DGX-Spark-RTX-5090-6000-PRO

- Licence: MIT, Copyright (c) 2026 MiaAI-Lab (Mia's AI Lab)
- Taken: figures. Speed with and without a drafter, and the memory used (`results/published/nvidia/`). The memory and
  the cache at one share (`guides/next-model-muse-glimmer.md`).
- Read: 1b71dc011010a3e2c373eafd8a41f12c7c7913fc on 2026-12-13

## MiaAI-Lab/Nemotron3.5-Lightning-DGX-Spark-RTX-5090-6000-PRO

- Licence: MIT, Copyright (c) 2025 NVIDIA Corporation
- Taken: figures. The memory one set-up uses (`results/published/nvidia/`). The cache and the longest request
  (`guides/next-model-nemotron-3-5-lightning.md`).
- Read: 38c16a403ea57f26f1828fa572270245ae51f01d on 2026-12-13

## MiaAI-Lab/Ornith-1.5-35B-A3B-DGX-Spark

- Licence: MIT, Copyright (c) 2026 Victor Cruz
- Taken: figures. Speeds at 1 to 24 requests and the cache size of one set-up (`results/published/nvidia/`). The cache
  at one share of memory (`guides/next-model-ornith-1-5.md`).
- Read: 9fd7fe7896230550fad1c773e85ad765292cfde5 on 2026-12-13

## MiaAI-Lab/Qwen3.8-27B-16gb-NVIDIA-GPUs-one-click-install

- Licence: MIT, Copyright (c) 2026 Mia'a AI Lab
- Taken: figures. Speeds on one RTX 5090, and the largest window that fits a memory budget at six sizes of the model
  (`results/published/nvidia/`). How far those windows lie from a formula's (`guides/memory-planner.md`).
- Read: bbb11db4b7ff688a62841c68e0892fa099bc3362 on 2026-12-13

## MiaAI-Lab/Qwen3.8-27B-DFlash2-EXL3-5.0bpw

- Licence: MIT, Copyright (c) 2025 Mia AI Lab
- Taken: figures. The memory kept free for a 27B model at 5 bits. Speeds of three ways to draft on one GB10
  (`results/published/nvidia/`).
- Read: 1242187390f780dba907e30659f1639fd0b491c8 on 2026-12-13

## MiaAI-Lab/Qwen3.8-27B-DGX-Spark-RTX-6000

- Licence: MIT, Copyright (c) 2026 MiaAI-Lab
- Taken: figures. The cache size at a window of one million tokens, in two types (`results/published/nvidia/`).
- Read: 608a48de75ba059fc9415947ad636a123935da15 on 2026-12-13

## MiaAI-Lab/Qwen3.8-27B-DGX-Spark-TensorFold

- Licence: Apache-2.0, Copyright 2026 the Qwen3.8-27B-DGX-Spark-TensorFold contributors
- Taken: figures. Speeds of Qwen3.8-27B on one GB10, two cache types compared, and prompts past 256K tokens
  (`results/published/nvidia/`).
- Read: c11ff138871cf43d12898d79dbfa4dc952d17ca4 on 2026-12-13

## MiaAI-Lab/Qwen3.8-27B-SGLang-DGX-Spark

- Licence: MIT, Copyright (c) 2026 MiaAI-Lab
- Taken: facts and figures. The gain from the fast processor cores, a start that ended in a restart of the machine,
  and the tokens one stream event carries. Three ways to draft compared, the speed at 1 to 16 requests, and the cache
  size (`results/published/nvidia/`).
- Read: 9fb18edf8cfb3364e8aa89258e6d5ab1fe1fd11a on 2026-12-13

## MiaAI-Lab/Qwen3.8-Flash-Dual-DGX-Sparks-TensorFold

- Licence: Apache-2.0, Copyright 2026 MiaAI-Lab
- Taken: figures. Speeds of Qwen3.8-Flash-Next on two machines with a GB10, in two builds of the model, and the cache
  size (`results/published/nvidia/`).
- Read: dc05c912342ec19467b3b7b686888de763f2ada1 on 2026-12-13

## MiaAI-Lab/Qwen4-35B-FP8-DGX-Spark

- Licence: Apache-2.0, Copyright 2026 MiaAI-Lab
- Taken: figures. The memory kept free for a 35B mixture of experts at 8 bits. Speeds of Qwen4-35B-A3B on one GB10
  under two drafters, and the cache size (`results/published/nvidia/`). The cache per token
  (`guides/next-model-qwen4-35b-a3b.md`).
- Read: 9d5ad0d9143afea23876a37e557eddc2b4670fc4 on 2026-12-13

## MiaAI-Lab/Qwen4-35B-RTX-PRO-6000

- Licence: Apache-2.0 (the licence file leaves the holder open and the repository has no NOTICE; the author is
  MiaAI-Lab)
- Taken: figures. Speeds of Qwen4-35B-A3B on one RTX PRO 6000 at 300 W and 600 W, and the cache size
  (`results/published/nvidia/`). The window that opens on one card (`guides/next-model-qwen4-35b-a3b.md`).
- Read: 2e1a7b9bdb71cf4de5b40bf56bef18a0a56ec831 on 2026-12-13

## NVIDIA/dgx-spark-playbooks

- Licence: Apache-2.0, Copyright 2025 NVIDIA Corporation
- Taken: facts. The page cache that holds memory back, the memory share to lower first, and the images and shares its
  vLLM and SGLang playbooks start with.
- Read: 8874c78db44843d7a94fd237f0e9e630294b845b on 2026-12-13

## SergiioB/intel-arc-pro-b70-inference-cookbook

- Licence: CC-BY-4.0, Copyright (c) 2026 SergiioB (https://creativecommons.org/licenses/by/4.0/); its code is MIT
- Taken: figures. Measured speeds of eleven models on one and two Intel Arc Pro B70 with five engines
  (`results/published/intel/`). Changed: selected, rearranged into this repository's format, in places rounded, the
  method told in our words. The lines stay under CC BY 4.0. No code is taken.
- Read: 7456d35377acd4c6d800cccb4ee304efa562d6e7 on 2026-12-13

## sgl-project/sglang

- Licence: Apache-2.0, Copyright 2023-2024 SGLang Team
- Taken: facts. The engine's images, arguments, routes and memory rules, and what its own settings for a GB10 came
  to (`engines/sglang/`).
- Read: 168f85b3a1d85935da845cef2dd7fdd777329db1 on 2026-12-13

## spark-arena/recipe-registry

- Licence: MIT, Copyright (c) 2026 Spark-Arena.com
- Taken: method. The lengths, depths and parallel requests of its benchmark profile (`guides/measuring-speed.md`).
- Read: 2fa1e7e17c9549d50738156b0ad09198c1a342a8 on 2026-12-13

## thc1006/qwen3.6-speculative-decoding-rtx3090

- Licence: MIT, Copyright (c) 2026 Hsiu-Chi Tsai (thc1006); its raw measurement files are CC0-1.0
- Taken: figures. Measured speeds of Qwen3.6-35B-A3B on one RTX 3090 with llama.cpp, by drafting method and number of
  requests (`results/published/`).
- Read: 869c5ea784961a1c8a76bda0f51a7ac1d36660c1 on 2026-12-13

## tonyd2wild/Nanbeige4.3-33B-W4A16-2x-RTX-3090

- Licence: Apache-2.0, Copyright 2026 Tony DeAngelo (Tech2Wild / 2Wild); its NOTICE names the base model
  Nanbeige/Nanbeige4.3-33B, Intel AutoRound and vLLM, used unmodified
- Taken: figures. Measured speeds and memory of Nanbeige4.3-33B W4A16 on two RTX 3090 with vLLM, 1 to 6 requests
  (`results/published/`).
- Read: b6e842de81f0ff77a6b1040179cdafcffcedeb3f on 2026-12-13

## turboderp-org/exllamav3

- Licence: MIT, Copyright (c) 2025 Turboderp
- Taken: facts. What the library loads, what its packages need and where none exists (`engines/exllamav3/article.md`).
- Read: cfb17699ac7a32108e6c60dd87b1c8b38c35e6e2 on 2026-12-13

## vcruz305/Ornith-1.5-35B-A3B-DGX-Spark

- Licence: MIT, Copyright (c) 2026 Victor Cruz
- Taken: figures. The same model on two engines (`results/published/nvidia/`), and what its first SGLang start
  needed: the compilers that ran at once and the memory share.
- Read: 6f0ff0a55237dc4290fd8e6ce6de76a4a44571e6 on 2026-12-13

## vllm-project/recipes

- Licence: Apache-2.0 (the repository names no copyright holder)
- Taken: facts. The image and the arguments the publisher starts the engine with on a GB10.
- Read: 1bea2252c77e7e8effaad2f3d7242f8495391586 on 2026-12-13

## vllm-project/vllm

- Licence: Apache-2.0 (the repository names no copyright holder)
- Taken: two error messages a person sees when a context does not fit, quoted so a log can be matched, and two issue
  reports of machines that stopped.
- Read: 5d8fb5b037fee1be5cb579ce992bf22ca201882e on 2026-12-13
