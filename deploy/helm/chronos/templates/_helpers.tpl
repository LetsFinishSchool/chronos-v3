{{- define "chronos.image" -}}
{{ .Values.image.repository }}:{{ required "image.tag is required (commit SHA)" .Values.image.tag }}
{{- end }}

{{- define "chronos.labels" -}}
app.kubernetes.io/name: chronos
app.kubernetes.io/instance: {{ .Release.Name }}
app.kubernetes.io/managed-by: {{ .Release.Service }}
{{- end }}

{{- define "chronos.selector" -}}
app.kubernetes.io/name: chronos
app.kubernetes.io/instance: {{ .root.Release.Name }}
app.kubernetes.io/component: {{ .component }}
{{- end }}

{{- define "chronos.podSecurity" -}}
securityContext:
  runAsNonRoot: true
  seccompProfile:
    type: RuntimeDefault
{{- end }}

{{- define "chronos.containerSecurity" -}}
securityContext:
  allowPrivilegeEscalation: false
  readOnlyRootFilesystem: true
  capabilities:
    drop: [ALL]
{{- end }}

{{- define "chronos.migrateJobSpec" -}}
backoffLimit: {{ .Values.migrate.backoffLimit }}
activeDeadlineSeconds: {{ .Values.migrate.activeDeadlineSeconds }}
template:
  metadata:
    labels:
      {{- include "chronos.selector" (dict "root" $ "component" "migrate") | nindent 6 }}
  spec:
    restartPolicy: Never
    imagePullSecrets:
      - name: {{ .Values.image.pullSecret }}
    {{- include "chronos.podSecurity" . | nindent 4 }}
    containers:
      - name: migrate
        image: {{ include "chronos.image" . }}
        imagePullPolicy: {{ .Values.image.pullPolicy }}
        args: [migrate]
        env:
          - name: DATABASE_URL
            valueFrom:
              secretKeyRef:
                name: {{ .Values.databaseSecret }}
                key: DATABASE_URL
        resources:
          requests: {cpu: 10m, memory: 16Mi}
          limits: {cpu: 200m, memory: 128Mi}
        {{- include "chronos.containerSecurity" . | nindent 8 }}
{{- end }}

{{- define "chronos.oidcEnv" -}}
{{- /* Set explicitly so that a changed default can never switch the test principal on. */ -}}
- name: CHRONOS_ENV
  value: production
- name: CHRONOS_PUBLIC_URL
  value: {{ required "oidc.publicUrl is required" .Values.oidc.publicUrl | quote }}
- name: CHRONOS_OIDC_ISSUER
  value: {{ required "oidc.issuer is required" .Values.oidc.issuer | quote }}
- name: CHRONOS_OIDC_CLIENT_ID
  value: {{ required "oidc.clientId is required" .Values.oidc.clientId | quote }}
{{- $secret := required "oidc.existingSecret is required (Secret with client-secret and session-keys, created by hand)" .Values.oidc.existingSecret }}
- name: CHRONOS_OIDC_CLIENT_SECRET
  valueFrom:
    secretKeyRef:
      name: {{ $secret }}
      key: client-secret
- name: CHRONOS_SESSION_KEYS
  valueFrom:
    secretKeyRef:
      name: {{ $secret }}
      key: session-keys
{{- with .Values.oidc.operatorRole }}
- name: CHRONOS_OPERATOR_ROLE
  value: {{ . | quote }}
{{- end }}
{{- end }}

{{- define "chronos.smtpCaDir" -}}/etc/chronos/smtp-ca{{- end }}

{{- define "chronos.smtpCaPath" -}}
{{ include "chronos.smtpCaDir" . }}/{{ .Values.smtp.caKey }}
{{- end }}

{{- define "chronos.smtpEnv" -}}
{{- with .Values.smtp }}
{{- if .host }}
- name: CHRONOS_SMTP_HOST
  value: {{ .host | quote }}
{{- if .port }}
- name: CHRONOS_SMTP_PORT
  value: {{ .port | toString | quote }}
{{- end }}
- name: CHRONOS_SMTP_FROM
  value: {{ required "smtp.from is required with smtp.host" .from | quote }}
- name: CHRONOS_SMTP_TLS
  value: {{ .tls | quote }}
{{- if .caSecret }}
- name: CHRONOS_SMTP_CA_FILE
  value: {{ include "chronos.smtpCaPath" $ | quote }}
{{- end }}
{{- if .user }}
- name: CHRONOS_SMTP_USER
  value: {{ .user | quote }}
- name: CHRONOS_SMTP_PASSWORD
  valueFrom:
    secretKeyRef:
      name: {{ required "smtp.existingSecret is required with smtp.user" .existingSecret }}
      key: password
{{- end }}
{{- end }}
{{- end }}
{{- end }}
