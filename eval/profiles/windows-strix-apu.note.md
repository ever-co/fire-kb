# windows-strix-apu.json

**Derived** from `cpu-only-8gb-laptop.json` by changing the facts listed below, and nothing else. It is a planning
fixture and **never evidence about hardware**: everything that is not listed is the base's, the names of
its devices included.

The written Windows laptop turned into an AMD mini-PC whose processor graphics may use most of 128 GB: the family unified-apu of the test matrix's cell 8, which no fixture had. No such machine exists in the project.

| Fact | Value here | Why |
|---|---|---|
| `/cpu/vendor` | `"amd"` | An AMD processor. |
| `/cpu/cores/performance` | `16` | Sixteen cores of one kind. |
| `/cpu/cores/efficiency` | `0` | No efficiency cores. |
| `/cpu/cores/physical` | `16` | Sixteen cores. |
| `/cpu/cores/logical` | `32` | Two threads per core. |
| `/memory/total_bytes` | `137438953472` | 128 GB of memory shared with the graphics. |
| `/memory/available_bytes` | `120259084288` | Most of it free. |
| `/memory/kind` | `"lpddr5x"` | Soldered low-power memory. |
| `/memory/configured_mts` | `8000` | Its configured speed. |
| `/memory/rated_mts` | `8000` | Its rated speed. |
| `/memory/bus_width_bits` | `256` | A 256-bit bus. |
| `/memory/theoretical_bandwidth_gbps` | `256.0` | 256 bits at 8000 MT/s, as the probe computes it. |
| `/power/form_factor` | `"desktop"` | A mini-PC. |
| `/power/battery_present` | `false` | No battery. |
| `/power/battery_percent` | `null` | No battery. |
| `/gpus/0/vendor` | `"amd"` | AMD processor graphics. |
| `/gpus/0/pci/vendor_id` | `"1002"` | AMD's PCI vendor id. |
| `/gpus/0/pci/device_id` | `"1586"` | A device id of target gfx1151 in the class rules' table. |
| `/gpus/0/shared_memory_bytes` | `103079215104` | 96 GB of the memory may be given to the graphics: above the 32 GiB line of the unified-apu family. |
| `/gpus/0/driver/version` | `null` | An AMD driver's version is not stated here. |
| `/gpus/0/driver/raw_version` | `null` | The same. |
| `/gpus/0/driver/date` | `null` | The same. |
| `/gpus/0/backends/vulkan` | `"ok"` | The Vulkan loader and AMD's driver are present. |
| `/gpus/0/driver/vulkan_api` | `"1.4.303"` | The Vulkan version the card's driver offers: a profile that states Vulkan `ok` states it (Fire's D-F02-78, R-K15-5). A current driver of the card offers Vulkan 1.4; 1.4.303 is the version Fire's own fixtures state. |
| `/unknown` | `[{"fact":"os.kernel","reason":"not_applicable"},{"fact":"os.distro","reason":"not_applicable"},{"fact":"os.distro_version","reason":"not_applicable"},{"fact":"os.hypervisor_vendor","reason":"not_applicable"},{"fact":"os.cloud_provider","reason":"not_applicable"},{"fact":"os.user_in_render_group","reason":"not_applicable"},{"fact":"os.container.runtime","reason":"not_applicable"},{"fact":"cpu.sockets","reason":"not_implemented_on_platform"},{"fact":"cpu.isa.neon","reason":"not_implemented_on_platform"},{"fact":"cpu.isa.dotprod","reason":"not_implemented_on_platform"},{"fact":"cpu.isa.i8mm","reason":"not_implemented_on_platform"},{"fact":"cpu.isa.bf16","reason":"not_implemented_on_platform"},{"fact":"cpu.isa.fp16","reason":"not_implemented_on_platform"},{"fact":"cpu.isa.sve","reason":"not_implemented_on_platform"},{"fact":"cpu.isa.sve2","reason":"not_implemented_on_platform"},{"fact":"cpu.isa.sme","reason":"not_implemented_on_platform"},{"fact":"cpu.numa_nodes","reason":"not_implemented_on_platform"},{"fact":"memory.cgroup_limit_bytes","reason":"not_applicable"},{"fact":"memory.unified","reason":"not_implemented_on_platform"},{"fact":"memory.gpu_wired_limit_bytes","reason":"not_applicable"},{"fact":"memory.measured_bandwidth_gbps","reason":"not_measured"},{"fact":"power.plan","reason":"not_implemented_on_platform"},{"fact":"power.thermal_state","reason":"not_implemented_on_platform"},{"fact":"network.online","reason":"not_implemented_on_platform"},{"fact":"network.metered","reason":"not_implemented_on_platform"},{"fact":"network.download_mbps","reason":"not_measured"},{"fact":"gpus[0].pci.address","reason":"not_implemented_on_platform"},{"fact":"gpus[0].vram_total_bytes","reason":"not_implemented_on_platform"},{"fact":"gpus[0].vram_free_bytes","reason":"not_implemented_on_platform"},{"fact":"gpus[0].uuid","reason":"not_implemented_on_platform"},{"fact":"gpus[0].driver.max_cuda","reason":"not_applicable"},{"fact":"gpus[0].driver.model","reason":"not_implemented_on_platform"},{"fact":"gpus[0].compute.cuda_cc","reason":"not_applicable"},{"fact":"gpus[0].compute.amd_gfx","reason":"not_applicable"},{"fact":"gpus[0].compute.metal_family","reason":"not_implemented_on_platform"},{"fact":"gpus[0].pcie.gen_current","reason":"not_implemented_on_platform"},{"fact":"gpus[0].pcie.gen_max","reason":"not_implemented_on_platform"},{"fact":"gpus[0].pcie.width_current","reason":"not_implemented_on_platform"},{"fact":"gpus[0].pcie.width_max","reason":"not_implemented_on_platform"},{"fact":"gpus[0].power_limit_watts","reason":"api_failed"},{"fact":"gpus[0].drives_display","reason":"not_implemented_on_platform"},{"fact":"gpus[0].removable","reason":"not_implemented_on_platform"},{"fact":"gpus[0].partitioned","reason":"not_implemented_on_platform"},{"fact":"storage[0].seq_read_mbps","reason":"not_measured"},{"fact":"storage[0].rand_read_4k_iops","reason":"not_measured"},{"fact":"storage[0].rand_read_64k_mbps","reason":"not_measured"},{"fact":"os.libc","reason":"not_applicable"},{"fact":"os.libc_version","reason":"not_applicable"},{"detail":"written profile: the reader that fills this was added after it was written","fact":"gpus[0].memory_heaps","reason":"library_absent"},{"fact":"gpus[0].driver.kernel_module","reason":"not_applicable"},{"detail":"written profile: the reader that fills this was added after it was written","fact":"gpus[0].compute.core_count","reason":"not_implemented_on_platform"},{"fact":"gpus[0].compute.apple_generation","reason":"not_applicable"},{"fact":"gpus[0].recommended_working_set_bytes","reason":"not_applicable"},{"detail":"written profile: the reader that fills this was added after it was written","fact":"gpus[0].links","reason":"not_implemented_on_platform"},{"detail":"written profile: the reader that fills this was added after it was written","fact":"memory.pressure","reason":"not_implemented_on_platform"},{"detail":"written profile: the reader that fills this was added after it was written","fact":"memory.commit_limit_bytes","reason":"not_implemented_on_platform"},{"detail":"written profile: the reader that fills this was added after it was written","fact":"memory.commit_used_bytes","reason":"not_implemented_on_platform"},{"detail":"written profile: the reader that fills this was added after it was written","fact":"gpus[0].processes","reason":"not_implemented_on_platform"},{"fact":"gpus[0].compute_mode","reason":"not_applicable"},{"fact":"gpus[0].mig_enabled","reason":"not_applicable"},{"fact":"gpus[0].mig_pending","reason":"not_applicable"},{"detail":"written profile: the reader that fills this was added after it was written","fact":"gpus[0].luid","reason":"not_implemented_on_platform"},{"detail":"written profile: the reader that fills this was added after it was written","fact":"gpus[0].vulkan_uuid","reason":"library_absent"},{"fact":"gpus[0].driver.version","reason":"not_implemented_on_platform"}]` | The driver version is not stated. |

The profile's hash is the digest of this document, so that no two fixtures share one; it is not the probe's
hardware fingerprint. The base's derived summary is dropped: the class is worked out again by the
release's own rules.

Do not edit this file or the profile. Change `windows-strix-apu.derived.json` and write both again with
`cargo run -p fire-eval --example fixtures -- write <this eval folder>` in the Fire repository.
