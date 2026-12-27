# Upgrading

## Downgrading

- A controller drops the conditions of its own domain (`portail.epheo.eu/...`) it no longer writes on its first pass.
- One released before that, such as 0.2.1, leaves them as they were. After downgrading to it, a GatewayClass keeps a stale `portail.epheo.eu/GatewaysIsolated=True` that a console may trust.
- Remove it by hand, `kubectl patch gatewayclass <name> --subresource=status --type=json -p '[{"op":"remove","path":"/status/conditions/<index>"}]'`, or edit the class so the older controller rewrites its conditions.
- 0.3.0 and older watch TLSRoute, TCPRoute and UDPRoute at alpha versions: downgrading to one needs the experimental channel's CRDs, the only ones that still serve them.
- An older controller ignores GRPCRoute and ListenerSet: their traffic stops, and their statuses stay as last written.
- 0.4.0 and older set a Gateway with no `replicas` back to one pod, whatever an autoscaler made it: write `replicas` first.

## From 0.5.0

- A listener with no address, the admin endpoint and the controller's sync port take IPv6 connections too. They took IPv4 only: on a host with a public IPv6 address, check that its firewall covers IPv6.
- To stay on IPv4, write `address: 0.0.0.0` on a config file's listener, and `--admin-address 0.0.0.0`. A Gateway without a Service stays on it where its pod holds an IPv4 address named in `spec.addresses`: a pod that holds none binds every interface.
- A load balancer that sends PROXY headers may now connect over IPv6: add its IPv6 range to the trusted sources.
- A config file with a listener without `address` and one on an IPv6 address, same port, no longer starts, as for an IPv4 address. `--validate-only` does not catch it. Give each its address.
- A port that another process holds on an IPv6 address can no longer be bound on every interface.

## From 0.4.0

- An HTTPS listener whose Gateway sets a client certificate `validation` in `spec.tls.frontend` was served to any client. It is now `Accepted=False`, reason `UnsupportedValue`, and closed, in mode `AllowInsecureFallback` too.
- Find them first: `kubectl get gateways -A -o json | jq -r '.items[] | select(.spec.tls.frontend) | "\(.metadata.namespace)/\(.metadata.name)"'`.
- A RequestRedirect with `scheme` and no `port` goes to that scheme's well-known port, 80 or 443. It kept the listener's when the request came by the same scheme. To keep a port such as 8443, write `port`.
- A ResponseHeaderModifier on a backendRef now applies when its rule has one too.
- A header a filter sets leaves as one line. One that came in several left in as many: a backend given `X-Forwarded-For` by a `set` may now see fewer.
- Where two entries of a `set` name one header, in any case, the first counts. HTTP/1 sent both, gRPC the last. Two of `Host` were refused, and still are by an older data plane: upgrade it before writing them.
- A rule's `timeouts.backendRequest` runs to the answer's last byte. It stopped at the first: a download or a stream that outlasts it is now cut. Raise it there, or unset it.
- `backendRequest: 0s` is no limit. It meant the default, 30 s to the first byte.
- A Managed Gateway's `spec.infrastructure` labels and annotations go on its Service and PodDisruptionBudget, not on what makes its pods ([deployment](deployment.md#labels-and-annotations)). They were ignored: check what yours ask for, a load balancer's settings above all.
- Apply this release's GatewayParameters CRD before setting `infrastructureMetadataOnPods`: the older one drops the field.
- A Gateway with no `replicas` in its GatewayParameters may be scaled by an autoscaler: the controller set it back to 1. It also no longer undoes a scale to 0.
- A request mirror's backend now does its work: its connection closed as soon as the copy was sent, and many servers cancel a request then. Expect more load on it, and its answers' bytes, dropped, on the data plane's network.
- An HTTP/1.0 client asking for keep-alive gets `Connection: close` and the close: a connection per request. It was left open without being told.
- An error a backend answers before it has the whole request body goes to the client at once, and the upload stops there. It waited for the upload's end. A backend that sends an error's head and still reads the rest before its body is cut short. HTTP/1 closes the connection after it, HTTP/2 the stream.
- A warning a request sets off is logged once per 10 s, with the count of those left out, whichever backend they met. An alert that counts log lines must add those counts. Connect and send errors have metrics; other warnings have none. `Backend ... failure #N` is a debug line now: alert on `UNHEALTHY` or `portail_backends_marked_unhealthy_total`.
- While DNS does not answer, a backend keeps its last addresses. Its requests got a 500 after the next refresh.
- A RateLimitPolicy now limits gRPC calls too, with `RESOURCE_EXHAUSTED`. It was reported in force and never applied to them.
- A gRPC client's own `Forwarded` and `X-Forwarded-Host`, `-Port`, `-Proto`, `-Scheme` and `-Ssl` are dropped, as over HTTP/1. A filter that sets `X-Forwarded-For` now replaces the list, the proxy's entry included.
- A `Host` that a filter sets on a gRPC call becomes its `:authority`. It went out beside the client's, which backends read instead. A value that is no authority, such as one with a space, is refused with its rule, and a config file with one does not load.
- A rule portail cannot apply, but for its matches, no longer takes its whole route down: the others are served, and `PartiallyInvalid=True` names it. Its requests get a 500 (`UNAVAILABLE` over gRPC) where they went by a broader route, by a newer one with the same match, or got a 404. The same goes for a route with no other rule, which stays `Accepted=False`.
- A failed gRPC connect counts in `portail_upstream_connect_errors_total`, as an HTTP/1 one does.
- A backendRef's `weight` is its share of the traffic. Each of its addresses had all of it: a headless Service of three pods drew three times its share.

## From 0.3.0

- Install Gateway API CRDs v1.7.0 first, standard or experimental channel. TLSRoute, TCPRoute and UDPRoute are watched at v1, which v1.4.1 does not serve: there these routes wait for their CRD, unserved, while HTTPRoute is served.
- The experimental channel serves both: 0.3.0 runs on it, so its CRDs can go first with 0.3.0 still running.
- The standard channel serves those kinds at v1 only: manifests written as `v1alpha2` or `v1alpha3` are refused on it. Rewrite them as `v1`, or keep the experimental channel.
- v1.7.0 installs ValidatingAdmissionPolicy `safe-upgrades.gateway.networking.k8s.io`: it refuses Gateway API CRDs older than v1.5, and experimental over standard. Reverting to v1.4.1 CRDs means deleting it first.
- BackendTLSPolicy needs data planes of this release: an older one refuses a configuration carrying one and keeps serving its last. Managed data planes follow the controller's `--dataplane-image`; upgrade Unmanaged ones before writing a policy.
- Apply this release's `deploy/install`: the controller's ClusterRole gains read and status patch for GRPCRoute, BackendTLSPolicy and ListenerSet, and ConfigMap read.
- A request mirror to a port with appProtocol `https` is sent over TLS: it went out in the clear.
- A `CORS` filter on an HTTPRoute needs data planes of this release, for the same reason: an older one refuses the configuration and keeps serving its last. Until now such a route was `Accepted=False`, reason `UnsupportedValue`.
- So does a rule's `retry`: until now the stanza was ignored, and a request was sent once. With data planes of this release a rule that has one retries, once by default, as the API defines it.
- With the experimental Gateway API CRDs, an HTTPRoute rule with `sessionPersistence` was served without it. It is now `Accepted=False`, reason `UnsupportedValue`.
- So is one with an `ExternalAuth` filter. Until now such a route was never seen: it got no status, or, edited in, its last version went on being served.
- The backend connect timeout (`backendTimeout`) defaults to 10 s, from 30 s: a backend that does not accept a connection fails over in a third of the time. A backend's answer still has 30 s, or a rule's `timeouts.backendRequest`.
- GRPCRoute is served: one naming a portail Gateway, ignored until now, attaches and gets its status.
- It needs data planes of this release too: an older one refuses a configuration carrying one and keeps serving its last. Upgrade Unmanaged data planes before writing a GRPCRoute.
- On a hostname with gRPC routes, TLS clients are offered h2 whatever `--http2`, and the hostname's HTTP requests then ride the h2 bridge. A plain port with gRPC routes takes h2c. Ports without gRPC routes are unchanged.
- A `Conflicted` listener's `Programmed=False` reason is its conflict, `HostnameConflict` or `ProtocolConflict`, instead of `Invalid`.

## From 0.2.1

- A Service backend whose addresses fall inside a network the Gateway attaches (its Network addresses, the networks it dials out on) is refused: the share of a backendRef left with none answers 500.
- To keep them, set `serviceEndpointsOnAttachedNetworks: Allowed` in the GatewayParameters of the GatewayClass or of the Gateway.
- Find them first: headless Services (`clusterIP: None`) and ExternalName Services routed to by such Gateways, whose endpoints sit in those networks' CIDRs.
- A Service backend's answer that is loopback, link-local, unspecified, broadcast or multicast is refused whatever the parameters. A standalone file is unchanged.
- An older controller sends no setting and marks no ClusterIP name: a data plane of this release refuses inside attached networks, as by default, and dials every name directly.
- A Gateway without a Service whose `spec.addresses` `IPAddress` values are on no data-plane pod now says so: `portail.epheo.eu/AddressesAssigned` `False` while another address is held, `Programmed` `False`, reason `AddressNotAssigned`, when none is. It binds as before.
- An Unmanaged data plane on a dial-out network should set `POD_IP` (`status.podIP` through the downward API): while that network is unresolved, a named address binds only on its pod IP's interface or a listening Network's.
- Routes to ExternalName Services are refused: `ResolvedRefs=False`, reason `InvalidKind`, and their share answers 500.
- To keep them, set `externalNameBackends: Allowed` in the GatewayParameters of the GatewayClass or of the Gateway.
- Find them first: `kubectl get svc -A --field-selector spec.type=ExternalName`, then the routes naming those Services.
- GatewayParameters `proxyProtocol` needs data planes of this release: an older one refuses the configuration and keeps serving its last. Managed data planes follow the controller's `--dataplane-image`.
- An older data plane sends no PROXY header to a Gateway backend, so a target trusting it closes those connections: upgrade data planes before naming Gateway backends.
- An older data plane sends no PROXY header to a Service port with appProtocol `portail.epheo.eu/proxy-v2` either: upgrade data planes before marking one.
- GatewayParameters `trustedSources` may name a Gateway: apply this release's CRD (`deploy/crds`) before writing one, as the older one requires `cidr`.
- GatewayParameters `networks[].listeners`: apply this release's CRD before writing it. The older one prunes the field unknown to it, and the network then takes listeners.
- `listeners: false` needs data planes of this release: an older one binds every interface, that network included, and reports no IP there, so Gateways trusting it trust nothing.
- An older data plane's reports name no Gateway uid: no backend or trust resolves from them until it runs this release.
- An Unmanaged Gateway's data planes are served on a TokenReview only: while reviews are busy or failing they get 503 and keep serving their last configuration.

## 0.1.x to 0.2.0

0.2.0 splits portail into a controller and one data plane per Gateway.
There is no compatibility path: install the controller, remove the old data planes and their RBAC, then recreate or reference the Gateways.
Plan a short outage per Gateway.

### What changed

- `--kubernetes`, `--gateway`, `--watch-shape` and `--manage-gateway-status` are gone: `portail controller` and `portail dataplane` replace them.
- Standalone mode (`portail --config FILE`) is unchanged, but for the duration parser below.
- The controller provisions each Gateway's data plane: portail-operator is not used any more.
- Data-plane pods have no RBAC and no API token: only the controller talks to the API server and reads Secrets.
- The controller writes every status, as field manager `portail-controller`, GatewayClass status included (`Accepted`, `supportedFeatures`).
- New CRD GatewayParameters: replicas, image, resources, Service type, Multus networks, and `provisioning: Unmanaged` for pods you write yourself.
- The RateLimitPolicy CRD moved from `examples/kubernetes/crds/` to `deploy/crds/`; `deploy/install` installs both CRDs.
- `--http2` and `--access-log` are data-plane flags: Managed data planes do not set them yet, Unmanaged ones can.

### Durations

Config files and Gateway API resources share one stricter duration parser:

- `+5s`, `1e3s`, `infs` and `nanms` no longer load.
- Durations of several units, such as an HTTPRoute timeout of `1m30s`, now apply; 0.1.x ignored them.

Check a config file before the upgrade: `portail --config FILE --validate-only`.

### From the plain manifests (DaemonSet or hand-written Deployments)

1. Install the controller. `--force-conflicts` takes over the ServiceAccount, ClusterRole and ClusterRoleBinding `portail-controller`, and the GatewayClass `portail`, which keep their names:

   ```bash
   kubectl apply --server-side --force-conflicts -k "https://github.com/epheo/portail//deploy/install?ref=v0.2.0"
   kubectl -n portail-system rollout status deploy/portail-controller
   ```

   Until step 2, the old `portail --kubernetes` pods and the controller both write Gateway status: same controllerName, and the old pods' ServiceAccount is now bound to the controller's ClusterRole. Status flaps meanwhile, without effect on traffic; step 4 heals it.

2. Delete the old data planes, their Services and, on OpenShift, their SCC. The old examples named them all `portail`:

   ```bash
   kubectl -n portail-system delete daemonset/portail deployment/portail service/portail --ignore-not-found
   kubectl delete scc portail --ignore-not-found
   ```

   The old `multi-network/http-single-namespace` example ran Deployment `portail` in the namespace it was applied to, not `portail-system`: delete it there too.

   ```bash
   kubectl -n <that namespace> delete deployment/portail --ignore-not-found
   ```

3. For each Gateway, choose:
   - Managed, the default: the controller creates `portail-<gateway>` (Deployment, Service, ServiceAccount) in the Gateway's namespace. A LoadBalancer Service gets a new address.
   - Unmanaged: keep your own pods, turned into data planes. See below.

4. Clear status written by 0.1.x, once per Gateway: fields only the old `portail` field manager owned would otherwise outlive a later listener removal. The controller rewrites status within a pass.

   ```bash
   kubectl -n <namespace> patch gateway <name> --subresource=status --type=merge -p '{"status":null}'
   ```

### From portail-operator

The controller does not adopt the operator's objects: delete the Gateways, then recreate them.

1. Save the Gateways without their status:

   ```bash
   kubectl get gateways -A -o yaml > gateways.yaml
   ```

   Strip `status`, `metadata.uid`, `metadata.resourceVersion`, `metadata.creationTimestamp` and `metadata.managedFields` from each item.

2. Uninstall the operator (its Subscription and CSV under OLM, or `kubectl delete -k config/default` from its repository) and its console plugin.

3. Delete the Gateways: garbage collection removes their `portail-<gateway>` Deployments, Services and PDBs.
   A delete that hangs on a finalizer: `kubectl -n <namespace> patch gateway <name> --type=merge -p '{"metadata":{"finalizers":null}}'`.

4. Delete what is left of the operator: the `portail-controller` ServiceAccounts it created in Gateway namespaces, its `portail-secrets` RoleBindings there (label `app.kubernetes.io/managed-by=portail-operator`), its `portail-operator-*` ClusterRoles and ClusterRoleBindings, and its namespace.
   Strip the finalizer it put on the GatewayClass; 0.2.0 manages none:

   ```bash
   kubectl patch gatewayclass portail --type=merge -p '{"metadata":{"finalizers":null}}'
   ```

5. Install the controller as above, with `--force-conflicts` for the GatewayClass fields the operator owned.

6. Recreate the Gateways. The operator's `--default-replicas` becomes GatewayParameters `replicas`, on the class or per Gateway: 0.2.0 defaults to 1 replica, the operator to 2.

### Hand-written pods as Unmanaged data planes

For pods the controller will not render: hostNetwork, `NET_ADMIN` init containers, static Multus IPs with a custom default route.

1. A GatewayParameters with `provisioning: Unmanaged`, referenced by the GatewayClass `spec.parametersRef` or by each Gateway `spec.infrastructure.parametersRef`.
2. A ServiceAccount `portail-<gateway>` in the Gateway's namespace, `automountServiceAccountToken: false`; an SCC names it instead of the old one.
3. In the pod template:
   - `serviceAccountName: portail-<gateway>`, `automountServiceAccountToken: false`, `terminationGracePeriodSeconds: 40`;
   - args `dataplane --gateway <namespace>/<name> --controller-address https://portail-controller.portail-system.svc:9443 --controller-ca-file /etc/portail/controller-ca/ca.crt`;
   - `--shutdown-delay 0s` for a single pod on a static IP, where no other endpoint takes over;
   - a projected token of audience `portail-controller.portail-system.svc` at `/var/run/secrets/portail.epheo.eu/controller`;
   - ConfigMap `portail-controller-ca` at `/etc/portail/controller-ca`, copied into the Gateway's namespace when it is not `portail-system`;
   - no TLS Secret volume: certificates come from the controller.
4. The same image version as the controller: data planes upgrade with it.

`examples/kubernetes/unmanaged/` is a complete example.

### Rolling back

Keep the 0.1.x manifests and image.

1. Scale the controller to zero: `kubectl -n portail-system scale deploy/portail-controller --replicas=0`.
2. Re-apply the 0.1.x objects; `kubectl replace` restores saved ones exactly.
3. Delete the data planes the controller created: `kubectl delete deploy,svc,pdb,sa -A -l app.kubernetes.io/managed-by=portail-controller`.
   With several portail installs, add their `portail.epheo.eu/controller-name` value to the selector: `kubectl get deploy -A -L portail.epheo.eu/controller-name` shows it.

GatewayParameters and the GatewayClass `parametersRef` are ignored by 0.1.x.
