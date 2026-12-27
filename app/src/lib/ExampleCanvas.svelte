<script lang="ts">
    import {
        Background,
        BackgroundVariant,
        SvelteFlow,
        useSvelteFlow,
        type EdgeTypes,
        type NodeTypes,
    } from '@xyflow/svelte';
    import { untrack } from 'svelte';
    import PartNode from './PartNode.svelte';
    import PowerEdge from './PowerEdge.svelte';
    import { editor as main, Editor } from './editor.svelte';
    import type { Example } from './examples.svelte';
    import { Labels } from './labels.svelte';
    import { Power } from './power.svelte';
    import { Room } from './room';
    import { setRunning } from './running';
    import { settings } from './settings.svelte';
    import { Sim } from './sim.svelte';
    import { Traces } from './traces.svelte';

    let { example }: { example: Example } = $props();

    const nodeTypes: NodeTypes = { part: PartNode };
    const edgeTypes: EdgeTypes = { power: PowerEdge };

    const editor = new Editor();
    const sim = new Sim(true);
    const labels = new Labels(editor);
    setRunning({
        editor,
        sim,
        power: new Power(editor, sim),
        traces: new Traces(editor),
        labels,
    });

    untrack(() => {
        editor.catalog = main.catalog;
        editor.replace(example.circuit, example.layout);
        sim.snapshot = example.snapshot;
    });

    const { fitView, getInternalNode } = useSvelteFlow();
    const room = new Room(editor, getInternalNode);
    let drawn = $derived(editor.nodes.every((n) => n.measured?.width));
    $effect(() => {
        if (!drawn) return;
        untrack(async () => {
            if (await room.make()) requestAnimationFrame(() => fitView());
        });
    });

    // Loads again when a part is used by changing a setting, such as a turret's target.
    let fresh = true;
    $effect(() => {
        const circuit = JSON.parse(editor.circuitKey);
        untrack(async () => {
            const starting = fresh;
            fresh = false;
            await sim.load(circuit, 0, starting);
            if (starting) await sim.settle();
        });
    });

    $effect(() => {
        const timer = setInterval(() => sim.step(), 100);
        return () => clearInterval(timer);
    });
</script>

<SvelteFlow
    id="example"
    bind:nodes={editor.nodes}
    bind:edges={editor.edges}
    {nodeTypes}
    {edgeTypes}
    fitView
    minZoom={0.05}
    deleteKey={null}
    nodesDraggable={false}
    nodesConnectable={false}
    elementsSelectable={false}
    onedgepointerenter={({ edge }) => (labels.hovered = edge.id)}
    onedgepointerleave={() => (labels.hovered = undefined)}
    forceColorMode={settings.colours}
>
    <Background variant={BackgroundVariant.Dots} gap={24} size={1.5} />
</SvelteFlow>
