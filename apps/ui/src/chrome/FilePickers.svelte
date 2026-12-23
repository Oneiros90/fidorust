<!-- The file dialogs of the browser, which `app.files` opens. -->
<script lang="ts">
	import { getAppSession } from '../app/appContext';

	const { files } = getAppSession();
</script>

<input
	bind:this={files.projectPicker}
	type="file"
	accept=".fcd,.txt"
	hidden
	onchange={files.onProjectPicked}
/>
<input
	bind:this={files.libraryPicker}
	type="file"
	accept=".fcl,.FCL"
	multiple
	hidden
	onchange={files.onLibrariesPicked}
/>
