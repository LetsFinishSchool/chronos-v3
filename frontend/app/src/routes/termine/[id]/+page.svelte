<script lang="ts">
  import { page } from "$app/state";
  import AppointmentDetailView from "#lib/appointments/AppointmentDetailView.svelte";
</script>

<AppointmentDetailView id={page.params.id ?? ""} />
