using System;
using System.Collections.Generic;
using System.Linq;
using System.Reflection;
using System.Text;
using Newtonsoft.Json;
using UnityEngine;

namespace Oxide.Plugins
{
    [Info("Wireyard Harness", "bennymxckz", "0.1.0")]
    [Description("Builds a circuit sent over RCON, runs a script of actions and records every port each frame.")]
    public class WireyardHarness : RustPlugin
    {
        private const float Spacing = 1.5f;
        private const float LaneWidth = 10f;
        private const float Height = 100f;

        private readonly Dictionary<int, Run> runs = new Dictionary<int, Run>();
        private int nextRun = 1;
        private Sampler sampler;

        private class Script
        {
            public List<EntitySpec> entities = new List<EntitySpec>();
            public List<WireSpec> wires = new List<WireSpec>();
            public List<ActionSpec> actions = new List<ActionSpec>();
            public float settle = 2f;
            public float duration = 5f;
            public int lane;
        }

        private class EntitySpec
        {
            public string id;
            public string prefab;
            public string[] inputs = new string[0];
            public string[] outputs = new string[0];
            public int? output;
            public int? amount;
            public int? charge;
            public bool? on;
            public int? level;
            public int? length;
            public int? target;
            public int? passthrough;
            public int? players;
            public int? fuel;
            public int? frequency;
            public string door;
            public bool running;
            public bool moving;
            public bool ringing;
            public int food;
            public string parent;
        }

        private class WireSpec
        {
            public string from;
            public int output;
            public string to;
            public int input;
        }

        private class ActionSpec
        {
            public float at;
            public string part;
            public string action;
            public int value;
        }

        private class Sample
        {
            public float t;
            public int frame;
            public Dictionary<string, int> values;
        }

        private class Event
        {
            public float t;
            public int frame;
            public string part;
            public string action;
            public int value;
        }

        private class Trace
        {
            public string status = "running";
            public string error;
            public float responsetime = IOEntity.responsetime;
            public int targetFrameRate = Application.targetFrameRate;
            public string game = Rust.Protocol.printable;
            public List<Sample> samples = new List<Sample>();
            public List<Event> events = new List<Event>();
        }

        private class Run
        {
            public Script script;
            public List<EntitySpec> stopped = new List<EntitySpec>();
            public Dictionary<string, IOEntity> parts = new Dictionary<string, IOEntity>();
            public List<BaseEntity> spawned = new List<BaseEntity>();
            public Trace trace = new Trace();
            public Dictionary<string, int> last = new Dictionary<string, int>();
            public float start = -1f;
        }

        private class Sampler : MonoBehaviour
        {
            public Action tick;

            private void LateUpdate() => tick?.Invoke();
        }

        private void OnServerInitialized()
        {
            sampler = ServerMgr.Instance.gameObject.AddComponent<Sampler>();
            sampler.tick = SampleAll;
        }

        private void Unload()
        {
            UnityEngine.Object.Destroy(sampler);
            foreach (var run in runs.Values)
                Cleanup(run);
        }

        [ConsoleCommand("wireyard.run")]
        private void RunCommand(ConsoleSystem.Arg arg)
        {
            if (!arg.IsAdmin) return;
            Script script;
            try
            {
                var json = Encoding.UTF8.GetString(Convert.FromBase64String(arg.FullString.ToString().Trim().Trim('"')));
                script = JsonConvert.DeserializeObject<Script>(json);
            }
            catch (Exception e)
            {
                arg.ReplyWith(Error($"bad script: {e.Message}"));
                return;
            }

            var run = new Run { script = script };
            var id = nextRun++;
            runs[id] = run;
            try
            {
                Build(run);
            }
            catch (Exception e)
            {
                Cleanup(run);
                run.trace.status = "failed";
                run.trace.error = e.Message;
                arg.ReplyWith(JsonConvert.SerializeObject(new { run = id, status = "failed", error = e.Message }));
                return;
            }

            timer.Once(script.settle, () => Begin(run));
            arg.ReplyWith(JsonConvert.SerializeObject(new { run = id, status = "running" }));
        }

        [ConsoleCommand("wireyard.result")]
        private void ResultCommand(ConsoleSystem.Arg arg)
        {
            if (!arg.IsAdmin) return;
            Run run;
            if (!runs.TryGetValue(arg.GetInt(0), out run))
            {
                arg.ReplyWith(Error("no such run"));
                return;
            }
            arg.ReplyWith(JsonConvert.SerializeObject(run.trace));
            if (run.trace.status != "running")
                runs.Remove(arg.GetInt(0));
        }

        [ConsoleCommand("wireyard.slots")]
        private void SlotsCommand(ConsoleSystem.Arg arg)
        {
            if (!arg.IsAdmin) return;
            var path = FindPrefab(arg.GetString(0));
            var io = path == null ? null : GameManager.server.FindPrefab(path)?.GetComponent<IOEntity>();
            if (io == null)
            {
                arg.ReplyWith(Error($"no IO prefab matches {arg.GetString(0)}"));
                return;
            }
            arg.ReplyWith(JsonConvert.SerializeObject(new
            {
                prefab = path,
                type = io.GetType().Name,
                bases = Bases(io.GetType()),
                consumption = io.ConsumptionAmount(),
                inputs = io.inputs.Select(s => new { name = s.niceName, kind = s.type.ToString() }),
                outputs = io.outputs.Select(s => new { name = s.niceName, kind = s.type.ToString() }),
            }));
        }

        [ConsoleCommand("wireyard.members")]
        private void MembersCommand(ConsoleSystem.Arg arg)
        {
            if (!arg.IsAdmin) return;
            var path = FindPrefab(arg.GetString(0));
            var io = path == null ? null : GameManager.server.FindPrefab(path)?.GetComponent<IOEntity>();
            if (io == null)
            {
                arg.ReplyWith(Error($"no IO prefab matches {arg.GetString(0)}"));
                return;
            }
            const BindingFlags all = BindingFlags.Public | BindingFlags.NonPublic | BindingFlags.Instance | BindingFlags.Static | BindingFlags.DeclaredOnly;
            var members = new Dictionary<string, object>();
            for (var t = io.GetType(); t != typeof(IOEntity).BaseType; t = t.BaseType)
                members[t.Name] = new
                {
                    fields = t.GetFields(all).Select(f => $"{f.FieldType.Name} {f.Name} = {(f.IsStatic ? f.GetValue(null) : f.GetValue(io))}"),
                    methods = t.GetMethods(all).Where(m => !m.IsSpecialName).Select(m => m.Name).Distinct(),
                };
            arg.ReplyWith(JsonConvert.SerializeObject(members));
        }

        [ConsoleCommand("wireyard.find")]
        private void FindCommand(ConsoleSystem.Arg arg)
        {
            if (!arg.IsAdmin) return;
            var text = arg.GetString(0);
            var matches = GameManifest.Current.entities
                .Where(p => p.IndexOf(text, StringComparison.OrdinalIgnoreCase) >= 0)
                .Where(p => GameManager.server.FindPrefab(p)?.GetComponent<IOEntity>() != null);
            arg.ReplyWith(JsonConvert.SerializeObject(matches));
        }

        private static IEnumerable<string> Bases(Type type)
        {
            for (var t = type.BaseType; t != null && t != typeof(IOEntity); t = t.BaseType)
                yield return t.Name;
        }

        private static string Error(string message) => JsonConvert.SerializeObject(new { error = message });

        private static string FindPrefab(string name)
        {
            if (string.IsNullOrEmpty(name)) return null;
            if (name.StartsWith("assets/")) return name;
            var suffix = "/" + name + ".prefab";
            return GameManifest.Current.entities
                .FirstOrDefault(p => p.EndsWith(suffix, StringComparison.OrdinalIgnoreCase))
                ?.ToLowerInvariant();
        }

        private void Build(Run run)
        {
            var script = run.script;
            var origin = new Vector3(0f, Height, script.lane * LaneWidth);

            for (var i = 0; i < script.entities.Count; i++)
            {
                var spec = script.entities[i];
                var position = origin + new Vector3(i * Spacing, 0f, 0f);
                var entity = Spawn(run, spec.prefab, position);
                // Some parts, like the furnace, keep their wires on a child.
                var io = entity as IOEntity ?? entity.children.OfType<IOEntity>().FirstOrDefault();
                if (io == null)
                    throw new Exception($"{spec.id}: {spec.prefab} is not an IO entity");
                run.parts[spec.id] = io;
                Configure(run, io, spec, position);
            }

            foreach (var wire in script.wires)
            {
                var from = run.parts[wire.from];
                var to = run.parts[wire.to];
                Connect(from, wire.output, to, wire.input);
            }

            run.stopped = script.entities.Where(e => e.running).ToList();
            foreach (var io in run.parts.Values)
            {
                io.MarkDirtyForceUpdateOutputs();
                io.SendNetworkUpdate();
            }
        }

        private static void Connect(IOEntity from, int outputSlot, IOEntity to, int inputSlot)
        {
            var output = from.outputs[outputSlot];
            var input = to.inputs[inputSlot];
            output.connectedTo.Set(to);
            output.connectedToSlot = inputSlot;
            output.connectedTo.Init();
            output.linePoints = new[]
            {
                output.handlePosition,
                from.transform.InverseTransformPoint(to.transform.TransformPoint(input.handlePosition)),
            };
            input.connectedTo.Set(from);
            input.connectedToSlot = outputSlot;
            input.connectedTo.Init();
        }

        private static BaseEntity Spawn(Run run, string prefab, Vector3 position)
        {
            var path = FindPrefab(prefab) ?? throw new Exception($"no prefab matches {prefab}");
            var entity = GameManager.server.CreateEntity(path, position, Quaternion.identity);
            if (entity == null)
                throw new Exception($"could not create {path}");
            // Without a foundation under them, deployables destroy themselves and
            // doors collapse.
            UnityEngine.Object.DestroyImmediate(entity.GetComponent<GroundWatch>());
            UnityEngine.Object.DestroyImmediate(entity.GetComponent<DestroyOnGroundMissing>());
            if (entity is StabilityEntity stability)
                stability.grounded = true;
            entity.Spawn();
            run.spawned.Add(entity);
            return entity;
        }

        private static void Configure(Run run, IOEntity io, EntitySpec spec, Vector3 position)
        {
            if (spec.output.HasValue && io is ElectricGenerator generator)
                generator.electricAmount = spec.output.Value;
            if (spec.amount.HasValue && io is ElectricalBranch branch)
                branch.branchAmount = spec.amount.Value;
            if (spec.charge.HasValue && io is ElectricBattery battery)
                Call(battery, "SetCharge", spec.charge.Value * 60f);
            if (spec.on.HasValue && io is ElectricSwitch electricSwitch)
                electricSwitch.SetSwitch(spec.on.Value);
            if (spec.frequency.HasValue && io is RFBroadcaster broadcaster)
                broadcaster.frequency = spec.frequency.Value;
            if (spec.frequency.HasValue && io is RFReceiver receiver)
            {
                RFManager.ChangeFrequency(receiver.frequency, spec.frequency.Value, receiver, isListener: true);
                receiver.frequency = spec.frequency.Value;
            }
            if (io is FuelGenerator fuelGenerator)
            {
                if (spec.fuel > 0)
                    fuelGenerator.inventory.AddItem(ItemManager.FindItemDefinition("lowgradefuel"), spec.fuel.Value);
                fuelGenerator.SetGeneratorState(spec.on == true);
            }
            if (io is FogMachine fogMachine)
                fogMachine.inventory.AddItem(ItemManager.FindItemDefinition("lowgradefuel"), 100);
            if (spec.length.HasValue && io is TimerSwitch timerSwitch)
                timerSwitch.timerLength = spec.length.Value;
            if (io is PowerCounter counter)
            {
                if (spec.target.HasValue)
                {
                    // The target has no public setter.
                    var field = typeof(PowerCounter).GetField("targetCounterNumber", BindingFlags.Public | BindingFlags.NonPublic | BindingFlags.Instance)
                        ?? throw new Exception("PowerCounter has no targetCounterNumber");
                    field.SetValue(counter, spec.target.Value);
                }
                counter.SetFlag(BaseEntity.Flags.Reserved2, spec.passthrough == 1);
            }
            if (spec.moving && io is IndustrialConveyor conveyor)
                Supply(run, conveyor, position);
            if (spec.food > 0 && io is BiofuelGenerator biofuel)
            {
                biofuel.inventory.AddItem(ItemManager.FindItemDefinition("corn"), 50);
                Call(biofuel, "SetStirred", spec.food == 2);
            }
            if (spec.ringing && io is Telephone phone)
                typeof(PhoneController)
                    .GetProperty("serverState", BindingFlags.Public | BindingFlags.NonPublic | BindingFlags.Instance)
                    .SetValue(phone.Controller, Telephone.CallState.Ringing);
            if (spec.parent != null)
                io.SetParent(Spawn(run, spec.parent, position), worldPositionStays: true);
            if (spec.door != null && io is DoorManipulator manipulator)
            {
                var door = Spawn(run, spec.door, position + new Vector3(0f, 0f, 0.5f)) as Door;
                if (door == null)
                    throw new Exception($"{spec.id}: {spec.door} is not a door");
                manipulator.targetDoor = door;
            }
        }

        /// Gives a conveyor a box of items to move.
        private static void Supply(Run run, IndustrialConveyor conveyor, Vector3 position)
        {
            var box = (StorageContainer)Spawn(run, "box.wooden.large", position + Vector3.back);
            box.inventory.AddItem(ItemManager.FindItemDefinition("wood"), 5000);
            var adaptor = (IOEntity)Spawn(run, "storageadaptor.deployed", position + Vector3.back);
            adaptor.SetParent(box, worldPositionStays: true);
            Connect(adaptor, 0, conveyor, 0);
            conveyor.OnIndustrialNetworkChanged();
        }

        /// Starts the machines that should be running once they have power.
        private static void StartMachines(Run run)
        {
            foreach (var spec in run.stopped.Where(e => run.parts[e.id].IsPowered()).ToList())
            {
                run.stopped.Remove(spec);
                var io = run.parts[spec.id];
                SetRunning(io, true);
                if (io.GetParentEntity() is ComputerStation station)
                {
                    var player = Spawn(run, "player", io.transform.position) as BasePlayer;
                    station.MountPlayer(player);
                }
            }
        }

        private static void SetRunning(IOEntity io, bool running)
        {
            if (io is IndustrialConveyor conveyor) conveyor.SetSwitch(running);
            if (io is IndustrialCrafter crafter) crafter.SetSwitch(running);
            if (io is DeployableBoomBox boomBox) boomBox.BoxController.ServerTogglePlay(running);
        }

        private void Begin(Run run)
        {
            run.start = Time.realtimeSinceStartup;
            SampleRun(run);
            foreach (var action in run.script.actions)
                timer.Once(action.at, () => Act(run, action));
            timer.Once(run.script.duration, () => Finish(run));
        }

        private void Act(Run run, ActionSpec action)
        {
            IOEntity io;
            if (!run.parts.TryGetValue(action.part, out io)) return;
            var spec = run.script.entities.First(e => e.id == action.part);
            switch (action.action)
            {
                case "press":
                    (io as PressButton)?.Press();
                    if (io is SeismicSensor && spec.level.HasValue)
                        SeismicSensor.Notify(io.transform.position, spec.level.Value);
                    if (io is StorageMonitor)
                        Call(io, "OnContainerChanged");
                    if (io is DigitalClock)
                        Call(io, "Ring");
                    if (io is ReactiveTarget target && !target.IsLowered())
                    {
                        // What a hit that knocks it down does.
                        target.SetFlag(BaseEntity.Flags.On, false);
                        target.SetFlag(BaseEntity.Flags.Reserved1, true);
                        target.QueueReset();
                        Call(target, "SendPowerBurst");
                    }
                    break;
                case "switch":
                    (io as ElectricSwitch)?.SetSwitch(action.value != 0);
                    (io as FuelGenerator)?.SetGeneratorState(action.value != 0);
                    SetRunning(io, action.value != 0);
                    break;
                case "detect":
                    if (io is BaseDetector detector)
                        Detect(detector, spec.players ?? 1, action.value != 0);
                    break;
                case "output":
                    if (io is ElectricGenerator generator)
                    {
                        generator.electricAmount = action.value;
                        generator.MarkDirtyForceUpdateOutputs();
                    }
                    break;
            }
            run.trace.events.Add(new Event
            {
                t = Time.realtimeSinceStartup - run.start,
                frame = Time.frameCount,
                part = action.part,
                action = action.action,
                value = action.value,
            });
        }

        /// What a detector does when something enters or leaves its trigger.
        private static void Detect(BaseDetector detector, int players, bool detecting)
        {
            if (detector is HBHFSensor)
                typeof(HBHFSensor)
                    .GetField("detectedPlayers", BindingFlags.Public | BindingFlags.NonPublic | BindingFlags.Instance)
                    .SetValue(detector, detecting ? players : 0);
            detector.SetFlag(BaseEntity.Flags.Reserved1, detecting);
            // The laser detector only passes power once it has also seen
            // something in its beam.
            if (detector is LaserDetector)
                detector.SetFlag(LaserDetector.Flag_Triggered, detecting);
            if (detector.ShouldTrigger())
            {
                if (detecting)
                    detector.OnDetectorTriggered();
                else
                    detector.OnDetectorReleased();
            }
            detector.MarkDirty();
        }

        private static void Call(object target, string method, params object[] args)
        {
            var info = target.GetType().GetMethod(method, BindingFlags.NonPublic | BindingFlags.Public | BindingFlags.Instance)
                ?? throw new Exception($"{target.GetType().Name} has no {method}");
            info.Invoke(target, args);
        }

        private void Finish(Run run)
        {
            SampleRun(run);
            run.trace.status = "done";
            Cleanup(run);
        }

        private static void Cleanup(Run run)
        {
            foreach (var entity in run.spawned)
                if (entity != null && !entity.IsDestroyed)
                    entity.Kill();
            run.spawned.Clear();
        }

        private void SampleAll()
        {
            foreach (var run in runs.Values.Where(r => r.trace.status == "running"))
            {
                StartMachines(run);
                if (run.start >= 0f)
                    SampleRun(run);
            }
        }

        private static void SampleRun(Run run)
        {
            var changed = new Dictionary<string, int>();
            foreach (var spec in run.script.entities)
            {
                IOEntity io;
                if (!run.parts.TryGetValue(spec.id, out io) || io == null || io.IsDestroyed) continue;
                for (var i = 0; i < spec.outputs.Length && i < io.outputs.Length; i++)
                    if (!string.IsNullOrEmpty(spec.outputs[i]))
                        Record(run, changed, $"{spec.id}.{spec.outputs[i]}", OutputValue(io, i));
                for (var i = 0; i < spec.inputs.Length && i < io.inputs.Length; i++)
                {
                    var slot = io.inputs[i];
                    var source = slot.connectedTo.Get();
                    if (!string.IsNullOrEmpty(spec.inputs[i]) && source != null)
                        Record(run, changed, $"{spec.id}.{spec.inputs[i]}", OutputValue(source, slot.connectedToSlot));
                }
                Record(run, changed, $"{spec.id}:powered", io.IsPowered() ? 1 : 0);
                Record(run, changed, $"{spec.id}:on", io.IsOn() ? 1 : 0);
                if (io is BaseDetector)
                    Record(run, changed, $"{spec.id}:detected", io.HasFlag(BaseEntity.Flags.Reserved1) ? 1 : 0);
                if (io is ElectricBattery battery)
                    Record(run, changed, $"{spec.id}:charge", Mathf.RoundToInt(battery.rustWattSeconds));
                if (io is BiofuelGenerator biofuel)
                    Record(run, changed, $"{spec.id}:cooking", biofuel.HasFlag(BiofuelGenerator.Flag_Cooking) ? 1 : 0);
                if (io is DoorManipulator manipulator && manipulator.targetDoor != null)
                    Record(run, changed, $"{spec.id}:open", manipulator.targetDoor.IsOpen() ? 1 : 0);
            }
            if (changed.Count > 0 || run.trace.samples.Count == 0)
                run.trace.samples.Add(new Sample
                {
                    t = Time.realtimeSinceStartup - run.start,
                    frame = Time.frameCount,
                    values = changed,
                });
        }

        /// What an output sends. A cable tunnel passes each input on directly
        /// rather than through GetPassthroughAmount.
        private static int OutputValue(IOEntity io, int slot)
        {
            if (io is CableTunnel)
                return ((int[])typeof(CableTunnel)
                    .GetField("inputAmounts", BindingFlags.NonPublic | BindingFlags.Public | BindingFlags.Instance)
                    .GetValue(io))[slot];
            return io.GetPassthroughAmount(slot);
        }

        private static void Record(Run run, Dictionary<string, int> changed, string key, int value)
        {
            int previous;
            if (run.last.TryGetValue(key, out previous) && previous == value) return;
            run.last[key] = value;
            changed[key] = value;
        }
    }
}
