# Deployment

## Prerequisites

- Kubernetes 1.28+, OpenShift and MicroShift included.
- Gateway API CRDs v1.7.0, standard or experimental channel. portail watches TCPRoute, TLSRoute and UDPRoute at v1, which older bundles do not serve: on those, those kinds wait for their CRD, and HTTPRoute is served meanwhile.

```bash
kubectl apply --server-side -f https://github.com/kubernetes-sigs/gateway-api/releases/download/v1.7.0/standard-install.yaml
```

## Install

Install a release, from its asset:

```bash
kubectl apply --server-side -f https://github.com/epheo/portail/releases/download/vX.Y.Z/install.yaml
```

Or from the repository at its tag:

```bash
kubectl apply --server-side -k "https://github.com/epheo/portail//deploy/install?ref=vX.Y.Z"
kubectl -n portail-system rollout status deploy/portail-controller
```

`deploy/install` names the image of the release that last set it.
At any other commit it runs an older image, possibly one without the `controller` subcommand.
A commit of main has its own image, `:sha-<full commit sha>`: set it in a kustomization of your own, then `kubectl apply --server-side -k <its directory>`:

```yaml
apiVersion: kustomize.config.k8s.io/v1beta1
kind: Kustomization
resources:
- https://github.com/epheo/portail//deploy/install?ref=<full commit sha>
images:
- name: ghcr.io/epheo/portail
  newTag: sha-<full commit sha>
```

That image renders Managed data planes of the same commit.

`deploy/install` creates:

- Namespace `portail-system`.
- The GatewayParameters and RateLimitPolicy CRDs.
- ServiceAccount `portail-controller`, its ClusterRole, its Role in `portail-system`, and their bindings.
- Deployment `portail-controller`, one replica.
- ClusterIP Service `portail-controller`, port 9443 (`sync`), which data planes dial.
- GatewayClass `portail`.

`deploy/ha` is the same with two controller replicas, a PodDisruptionBudget and a soft spread across nodes.
It is for multi-node clusters: on a single node both replicas sit on that node, and the budget of one available blocks its drain.

```bash
kubectl apply --server-side -k "https://github.com/epheo/portail//deploy/ha?ref=vX.Y.Z"
```

Another image, such as a mirror, goes through a kustomization of your own:

```yaml
apiVersion: kustomize.config.k8s.io/v1beta1
kind: Kustomization
resources:
- https://github.com/epheo/portail//deploy/install?ref=vX.Y.Z
images:
- name: ghcr.io/epheo/portail
  newName: registry.example.com/portail
  newTag: X.Y.Z
```

Managed data planes still run the image the controller was built for: set GatewayParameters `image`, or the controller's `--dataplane-image`, to the mirror too.

## Architecture

One image, two Kubernetes modes:

- `portail controller`: watches Gateway API resources cluster-wide, translates each Gateway into its data plane's configuration, provisions data planes and writes every status. Leader-elected: standbys keep their caches warm and write nothing.
- `portail dataplane --gateway <ns>/<name>`: serves one Gateway. It has no Kubernetes client, no RBAC and no API token: it long-polls the controller over TLS, `POST /v1/sync/<ns>/<name>` on port 9443, and reports which listeners it bound. One opt-in exception, for pods that reach only the apiserver: [Primary UDN](#primary-udn).

One data plane serves exactly one Gateway: Gateways never share a route table or a socket.
TLS keys travel only from the controller to the data plane of the Gateway that references them, and stay in its memory.
Only the controller reads Secrets.

A route edit reaches the data planes in tens of milliseconds (17 ms at the median, measured on kind): the controller translates on the change's first event and answers the held polls at once.

## Managed Gateways

By default the controller provisions each Gateway of class `portail`, in the Gateway's namespace, named `portail-<gateway>`:

- a ServiceAccount, without an API token;
- a Deployment running `portail dataplane`;
- a Service, unless its type resolves to `None`;
- a PodDisruptionBudget, with more than one replica.

Each object carries a controller ownerReference to its Gateway: deleting the Gateway garbage-collects them.
Each also carries label `portail.epheo.eu/controller-name`, the install's `--controller-name` as a label value: another portail install, with another controller name, never updates or deletes it.
An object of a wanted name the Gateway does not own is never touched: the Gateway reports `Programmed=False`, reason `Invalid`, `name conflict: <Kind>/<name> is not owned by this Gateway`.
A Gateway whose class changes to another controller's has its objects deleted.

A name longer than a label allows is cut and suffixed with a hash of the full name, as is a Gateway name with dots.

### Ports and privileges

- With a Service, each published port below 1024 binds an unprivileged target port, from 8000 up; other ports bind themselves. The pods drop every capability: restricted Pod Security, OpenShift `restricted-v2`.
- Without a Service, the data plane binds the published ports. A port below 1024 adds `NET_BIND_SERVICE` and nothing else.
- The image carries `cap_net_bind_service` as a file capability (`+p`, not `+ep`): portail raises it when the pod allows it, and the same image still runs where the pod drops it.
- Listener changes never roll the pods: the Deployment declares no listener ports.

### Addresses

- LoadBalancer Service: `status.addresses` is its ingress and its externalIPs. An `IPAddress` in `spec.addresses` is not requested from the provider: one the provider assigns anyway is held as it is; any other goes on the Service's externalIPs when allowed (see [externalIPs](#externalips)), else `Programmed` is `False`, reason `AddressNotUsable`.
- ClusterIP or NodePort Service: the cluster IP and its externalIPs. An `IPAddress` in `spec.addresses` goes on the Service's externalIPs when allowed, else `AddressNotUsable`.
- No Service: what the data planes report: the `IPAddress` values of `spec.addresses` found on a pod, resolved Network addresses, else each pod's first interface IP.
- An address already on a pod interface, or a `portail.epheo.eu/Network` entry, is bound specifically. Other addresses, such as a LoadBalancer VIP, are not bound; with no local address, listeners bind all interfaces.
- A listener that gains a local address leaves all interfaces for it in the same apply, and goes back when it loses it.
- A listener whose published port changes while its bound port stays reopens that socket in the same apply, to route and terminate as the new port.
- A Network entry with no IP on the pod binds nothing, never all interfaces: `Programmed` is `False` with reason `AddressNotUsable`.
- No Service: an `IPAddress` in `spec.addresses` that no data plane holds is named in `portail.epheo.eu/AddressesAssigned`, `False`, reason `AddressNotAssigned`, with why for each address. `Programmed` stays `True` while another address of the Gateway is held, so a missing rented IP never takes the other listeners down.
- None of the spec's addresses held: `Programmed` is `False`, reason `AddressNotAssigned`.
- The condition goes once every address is held. With no data plane at the served version, what was written stays.

## GatewayParameters

Group `portail.epheo.eu`, version `v1alpha1`, namespaced:

```yaml
apiVersion: portail.epheo.eu/v1alpha1
kind: GatewayParameters
metadata:
  name: public
  namespace: portail-system
spec:
  provisioning: Managed      # Managed | Unmanaged
  replicas: 1                # Managed; at least 1; unset, one or an autoscaler's
  image: ghcr.io/epheo/portail:X.Y.Z   # Managed; default: the controller's --dataplane-image
  resources: {}              # Managed; a core/v1 ResourceRequirements
  service:
    type: LoadBalancer       # LoadBalancer | ClusterIP | NodePort | None
  networks:                  # Managed; Multus NetworkSelectionElements
  - name: br-ex-network
    namespace: default
    ips: ["172.16.87.21/24"]
    gateway: ["172.16.87.1"]
    listeners: true          # false: dial out only, see Networks to dial out on
  controllerTransport: Direct  # Managed; Direct | APIServerProxy, see Primary UDN
  externalNameBackends: Refused  # Refused | Allowed
  serviceEndpointsOnAttachedNetworks: Refused  # Refused | Allowed
  proxyProtocol:             # see PROXY protocol
    trustedSources:
    - cidr: 10.250.0.0/16
    - gateway: {namespace: portail-edge, name: edge}
  infrastructureMetadataOnPods: Refused  # Managed; Refused | Allowed; the GatewayClass's only
  accessLog: Disabled        # Managed; Disabled | Stdout
  http2: Disabled            # Managed; Disabled | Enabled
```

Referenced from:

- a GatewayClass, `spec.parametersRef` with its `namespace`: defaults for the class;
- a Gateway, `spec.infrastructure.parametersRef`, in the Gateway's namespace: overrides for that Gateway.

Built-in defaults, then the class's, then the Gateway's: a set field wins field by field; `networks`, `resources` and `proxyProtocol` replace whole.

Defaults:

- `provisioning: Managed`, `replicas` unset: one pod, which an autoscaler may scale.
- `resources`: requests `100m`/`64Mi`, limits `2`/`256Mi`. The data plane runs one worker thread per CPU of its limit, at most 4.
- Memory per idle connection: 3 to 5 KiB for a TCPRoute or TLS passthrough tunnel; about 7.5 KiB for an HTTP/1.1 keep-alive connection, 18 KiB over terminated TLS; about 16 KiB for an upgraded one (a WebSocket). The `256Mi` limit holds some thirty thousand idle HTTP connections, over ten thousand over TLS, or several tens of thousands of tunnels: raise `resources` for more.
- `service.type`: `None` when the Gateway has a Network address or `networks` is set, a network it only dials out on included, else `LoadBalancer`.
- `controllerTransport: Direct`.
- `externalNameBackends: Refused`: a backendRef to a Service of type ExternalName is `ResolvedRefs=False`, reason `InvalidKind`, and its share of requests answers 500. Managed and Unmanaged alike.
- `serviceEndpointsOnAttachedNetworks: Refused`, Managed and Unmanaged alike: see [Service backends on attached networks](#service-backends-on-attached-networks).
- `proxyProtocol`: no trusted source; no connection is read for a header.
- `accessLog: Disabled`. `Stdout`: one JSON line per HTTP response on the data plane's stdout (`--access-log=-`); a sink slower than the request rate sheds lines, counted in `portail_access_log_dropped_total`, rather than slowing requests.
- `http2: Disabled`. `Enabled`: TLS-terminate listeners offer h2 by ALPN (`--http2`), each stream bridged through the HTTP/1.1 engine at more CPU per request than HTTP/1.1.
- `accessLog` and `http2` are data-plane flags: changing either rolls the Gateway's Deployment. They set nothing on an Unmanaged Gateway, whose owner passes the flags.

Rules:

- `networks[].ips` requires `replicas: 1`: one static IP cannot sit on two pods.
- `service.externalIPs` is set only in the GatewayClass's parameters; on a Gateway's own, the Gateway is `Accepted=False`, reason `InvalidParameters`.
- A Network address naming a network `networks` attaches with `listeners: false` is invalid: a Network address binds listeners.
- An `IPAddress` inside such a network is invalid once its CIDRs are read: it would never bind.
- A missing or invalid GatewayParameters makes the Gateway `Accepted=False`, reason `InvalidParameters`; on a class, the class and its Gateways.
- Invalid parameters change nothing that runs: the last configuration and the provisioned objects stay, so a typo never takes a Gateway down.

Multus: the pods get `k8s.v1.cni.cncf.io/networks` with `networks`, then each Network address not already listed.

### Labels and annotations

A Managed Gateway's `spec.infrastructure.labels` and `annotations` go on its Service and PodDisruptionBudget:

```yaml
spec:
  infrastructure:
    annotations:
      metallb.io/address-pool: public
```

- The controller's own labels win over them, and keys under `portail.epheo.eu/` are left out.
- Leave out a key another controller writes back, such as `cloud.google.com/neg-status`: the two would undo each other without end.
- A value the apiserver refuses gives `Programmed=False`, with its message. The Gateway's later changes wait too, a new listener's port included.

The pods, and the Deployment and ServiceAccount behind them, have none of it by default:

- Such metadata may change a pod's image, inject a sidecar, attach a network, or make the pod an endpoint of another Service.
- `infrastructureMetadataOnPods: Allowed` in the GatewayClass's parameters puts it there too.
- A Gateway's own parameters cannot set it: it would be `Accepted=False`, reason `InvalidParameters`.
- Any Gateway of the cluster may name that class. Allow it where whoever edits a Gateway may create pods in its namespace, or restrict the class by admission.
- Allowed, any change to the metadata rolls the pods, a load balancer's annotation included.
- Multus annotations never go on the pods from there: networks come from `networks` and the Gateway's Network addresses.
- The Gateway API feature `GatewayInfrastructurePropagation` asks for the metadata on the pods, so portail does not claim it.

### externalIPs

Off by default: no Gateway's Service gets an externalIP.

The GatewayClass's parameters allow some, Managed Gateways with a Service only:

```yaml
spec:
  service:
    externalIPs:
      allowedCIDRs: ["192.0.2.0/28"]   # network addresses only, at most 64
```

- An `IPAddress` of a Gateway's `spec.addresses` inside one of those CIDRs goes on its Service's `spec.externalIPs`.
- One address, one Gateway: of the Gateways asking for an allowed address, the oldest holds it (creationTimestamp, then namespace and name). The others are `Programmed=False`, reason `AddressNotUsable`, "in use", naming the holder only in their own namespace.
- Outside the list, or with no list: `AddressNotUsable`. The Gateway's listeners still serve on its Service's other addresses.
- An IPv4 address written in its IPv4-mapped IPv6 form (`::ffff:192.0.2.5`) is `AddressNotUsable`: write it as IPv4.
- Any Gateway of the class may ask for a listed address, and the oldest asker holds it: a refused asker is next in line if the holder goes. Tenants kept apart need their own GatewayClass and list.
- A Service that is not a Gateway's is not seen: keep out of the list any address another Service already carries.
- A malformed entry makes the GatewayClass `Accepted=False`, reason `InvalidParameters`, never a shorter list.
- Only addresses routed to the nodes for Gateways belong in the list, never a node's or the control plane's: a Service's externalIPs take that address's traffic on every node (CVE-2020-8554).
- Whoever can edit the GatewayParameters the GatewayClass names can widen the list: keep that namespace the cluster administrator's.
- A cluster that refuses externalIPs (the `DenyServiceExternalIPs` admission plugin) refuses the Service: `Programmed=False`, reason `Invalid`, with the apiserver's message.

### Service backends on attached networks

Whoever can write a Service's Endpoints picks the addresses its headless name answers with, and whoever writes an ExternalName Service picks its target's.
The data plane dials those addresses from its own pod: a route to such a Service could reach a network the Gateway attaches for the platform, transit and the other Gateways on it, or the pod itself.

The controller marks, in each snapshot, the backend names cluster DNS answers with a VIP: Services with a real clusterIP, not headless, not ExternalName, among those this Gateway routes to.
Every other name is dialed directly: a headless Service, an ExternalName Service (a portless one has no override, so its name answers its target's addresses), an override target, an unknown name.

With `serviceEndpointsOnAttachedNetworks: Refused`, the default:

- An address a Service backend or a mirror resolves to inside an attached network is never dialed: the CIDRs of the Gateway's Network addresses and of the networks it dials out on.
- An attached network with no CIDRs read (its NetworkAttachmentDefinition missing or naming no subnet, or a Network address with none): no address dialed directly can be told outside it, so every one is refused. A marked ClusterIP still serves: OVN cannot route its VIP onto a secondary network.
- A `networks[]` attachment the Gateway listens on without naming it as a Network address is not read, so not covered: name it as a Network address, or fence it.
- `Allowed` dials them, for a platform serving hosts on a network it attaches.

Whatever this field says, an address that is the pod's own is refused: loopback (127.0.0.1 would reach the data plane's admin port), link-local (169.254.169.254, a cloud metadata endpoint), unspecified, broadcast or multicast.

Both checks run on every address a Service backend or a mirror resolves to, a marked ClusterIP's included: a real VIP is never either, and a Service turned ExternalName since its last snapshot is caught when the DNS refresh resolves it again.
IPv4-mapped addresses and the NAT64 prefix `64:ff9b::/96` count as the IPv4 address they stand for.

- A backendRef left with no address has its share answer 500, an L4 connection closed, as for an invalid ref; a mirror left with none is dropped.
- Gateway backends are never refused: they are dialed on the network both share.
- All this holds for a configuration from the controller only: a standalone file's backends are its owner's, loopback included.
- A backend named by an IP address goes unchecked: only tests and hand-made snapshots name one. The controller refuses a backendRef whose name is an IP address (`ResolvedRefs=False`, reason `InvalidKind`), and its converted names never are one.
- An older controller marks no name: every name then counts as dialed directly.

Only the data plane sees the DNS answers, so route status says nothing of a refused address.
Each refused address counts in `portail_backend_addresses_refused_total`, counted at each route table build (an apply, or a DNS refresh that finds a name's addresses changed), and a debug line names the Service.

### Replicas

| | `replicas: 1` | `replicas: 2` |
|---|---|---|
| PodDisruptionBudget | none | `maxUnavailable: 1` |
| Rollout | surge 1, unavailable 0; `Recreate` with static `ips` | surge 1, unavailable 0 |
| Node drain | a gap: the replacement's start, less the shutdown delay | none |
| Controller down, a pod restarts | dark until the controller returns | the other replica serves |

Two replicas spread across nodes when there are several.

`replicas` unset starts at one, and leaves the number to an autoscaler on the Deployment, `portail-<gateway>`.
Set, in the GatewayClass's parameters too, the controller puts it back.
Unsetting it goes to one pod, unless another field manager holds the number: first `kubectl apply --server-side --field-manager=<yours>` the Deployment with only its current `replicas`.
Scaled to 0 by hand, it stays there.
Pods of an unset `replicas` spread as two do. Their PodDisruptionBudget is yours to add: the controller writes none, as two on one pod block its eviction.
Static `ips` still hold it to one, with `Recreate`: an autoscaler left there fights the controller.

### Networks to dial out on

`networks[].listeners: false` attaches a network the data plane only dials out on, Managed or not (Unmanaged pods attach it themselves):

- No listener binds on its interface: the one holding an IP inside its CIDRs. Every address on that interface is left out, any family, inside the CIDRs or not.
- Its data planes still report their IP there: Gateway backends are reached on it, and Gateways trusting this one trust that IP.
- Where such a Gateway would bind every interface (no local address, or only a LoadBalancer VIP), it binds each local IP off these interfaces instead.
- That list is read at each apply: an address the pod gains later binds at the next apply. Every other Gateway keeps every interface, which follows addresses as they come.
- Loopback is never in that list: such a Gateway no longer answers on 127.0.0.1.
- Its NetworkAttachmentDefinition gone, or naming no subnet: its interface cannot be told apart, so the Gateway binds only the addresses it names, as for a Network address not resolved; with none, nothing binds and `Programmed` is `False`, reason `AddressNotUsable`.
- Meanwhile a named address binds only on an interface known to listen: the one holding a resolved listening Network's IP, or the pod's own IP. Every other interface may be the unresolved network's, and its addresses are reported among the dial-out ones.
- The pod's own IP is `POD_IP`, which Managed pods get from `status.podIP` through the downward API: the kubelet's word, not the pod's. An Unmanaged pod without `POD_IP` knows only its listening Networks' interfaces.
- A `listeners: false` network must never be the pod's primary network: `POD_IP` would sit on it, its interface would count as listening, and named addresses would bind there.
- A named address held back says why in `portail.epheo.eu/AddressesAssigned`, or in `Programmed` when nothing binds.
- A dial-out interface not yet holding its IP is not recognized as dial-out: its other addresses bind until the next apply. CNI configures interfaces before the container starts, so a running data plane does not meet one.
- It does not change the Service default: a Gateway with `networks` gets `None`. An edge behind a LoadBalancer sets `service.type: LoadBalancer`.
- Only platform namespaces attach such a network to Gateways; the edge is the case it is for ([Edge mode](#edge-mode)).

### PROXY protocol

`proxyProtocol.trustedSources`: up to 16 sources whose connections open with a PROXY protocol v2 header, Managed and Unmanaged alike.
Each is exactly one of:

- `cidr`: a network address, as written.
- `gateway: {namespace, name}`: a Gateway of this controller. Trusted, each as a host: the address each of its live data planes reports on a network both Gateways name, inside that network's CIDRs on both sides, a listener bound there or not. This Gateway names it as a `portail.epheo.eu/Network` address; the named one, as a Network address or a network it dials out on. Never another of its addresses. Nothing while none reports, or when this Gateway has no Network address.
- At most 64 trusted addresses per Network, one per instance, the first instances by id; the rest are counted in `portail_gateway_addresses_truncated_total`.
- An address a live instance of another Gateway reports is never trusted.
- This Gateway is reconciled when where the named one is reachable moves.


- The client the header names stands for the connection: `X-Forwarded-For`, access logs, rate limits.
- A trusted source that sends no header, a malformed one, or one for anything but a TCP client is closed; LOCAL keeps its own address.
- Other sources are never read for one.
- Trust only what sends a header on every connection, and nothing a tenant can run: whoever sends from a trusted address names any client it likes.
- Details: [configuration](configuration.md#proxy-protocol).

### Gateway backends

A route's backendRef may name another Gateway of this controller, reached on a network both share:

```yaml
backendRefs:
- group: gateway.networking.k8s.io
  kind: Gateway
  name: publish
  namespace: p-publish   # a ReferenceGrant there must allow it
  port: 443              # one of its listener ports
```

- HTTPRoute, TLSRoute and TCPRoute; a UDPRoute or a request mirror naming a Gateway is `ResolvedRefs=False`, reason `InvalidKind`.
- Another namespace: a ReferenceGrant in the target's, `to: [{group: gateway.networking.k8s.io, kind: Gateway}]`.
- The target names the network as a `portail.epheo.eu/Network` address; the referencing Gateway, as a Network address or a network it dials out on ([Networks to dial out on](#networks-to-dial-out-on)), of the same name.
- Its endpoints: each live instance of the target, at its IP on that Network, inside the Network's CIDRs, where it bound that listener. An interface on another network never counts, whatever its address.
- At most 64 endpoints per Network and port, one per instance and listener, the first instances by id: a report listing more never crowds out the others. What a cap leaves out is counted in `portail_gateway_addresses_truncated_total`.
- A pass that fails, such as on invalid parameters, keeps the configuration last served, but drops the endpoints of a Gateway deleted since, and the trust in an address a named Gateway holds no more: deleted, or its instance left or lapsed.
- A Gateway whose parameters fail is still reconciled when a Gateway its last trust was for moves.
- The referencing Gateway is reconciled when where the target is reachable moves (an address, its listeners, the target gone), never on its other changes.
- No live instance there yet: its share answers 503, or the connection closes, until one reports. An invalid ref's share answers 500.
- Every connection to it opens with a PROXY protocol v2 header naming the client.
- HTTP opens one connection per request to it: a header names one client, so none is pooled or reused.
- The shared network must have subnets (IPAM on): OVN-Kubernetes then pins each pod's IP as well as its MAC, so no pod sends from a Gateway's address.
- Never put the shared network's CIDR in `trustedSources`: every Gateway on it could then name any client. The target names the referencing Gateway instead: [Edge mode](#edge-mode).
- A target that does not trust the sender reads the header as request bytes and closes the connection.

### PROXY protocol to a Service

A Service port opts in to a PROXY protocol v2 header naming the client, for a server that reads one, such as one terminating its own TLS behind a passthrough listener:

```yaml
ports:
- name: https
  port: 8443
  appProtocol: portail.epheo.eu/proxy-v2
```

- Every portail connection to that port opens with the header: TCPRoute, TLSRoute and HTTPRoute alike. A UDPRoute sends none.
- HTTP opens one connection per request to it, as to a Gateway backend: none is pooled or reused.
- The port has one appProtocol, so not `https` too: portail never re-encrypts to it. A server terminating TLS takes a TLSRoute.
- A request mirror to it sends no header: its copies fail.
- Its server must expect the header on every connection from portail, or each closes.
- The server trusts the header by the connection's source address. A CIDR on the pod network covers every pod there, and any of them could name any client.
- So admit only the sending Gateway's pods to that port, both selectors in one peer:

```yaml
apiVersion: networking.k8s.io/v1
kind: NetworkPolicy
metadata: {name: from-edge, namespace: idm}
spec:
  podSelector: {matchLabels: {app: idm}}
  policyTypes: [Ingress]
  ingress:
  - from:
    - namespaceSelector: {matchLabels: {kubernetes.io/metadata.name: portail-edge}}
      podSelector: {matchLabels: {gateway.networking.k8s.io/gateway-name: edge}}
    ports: [{port: 8443}]
```

### Backend TLS

A BackendTLSPolicy makes HTTP connections to a Service TLS, and checks the certificate:

```yaml
apiVersion: gateway.networking.k8s.io/v1
kind: BackendTLSPolicy
metadata: {name: api, namespace: apps}
spec:
  targetRefs:
  - {group: "", kind: Service, name: api, sectionName: https}
  validation:
    hostname: api.apps.svc
    caCertificateRefs:
    - {group: "", kind: ConfigMap, name: api-ca}
```

- The policy alone makes the connection TLS: no `appProtocol: https` needed.
- `sectionName` is a Service port's name; without it the policy covers every port. A port's own policy beats the Service's.
- `hostname` is the SNI, and the name the certificate must carry; with `subjectAltNames` set, one of those must be on it instead.
- `caCertificateRefs` name ConfigMaps of the policy's namespace, each with a `ca.crt` of PEM certificates. `wellKnownCACertificates: System` trusts the data plane host's store. The Managed image is ubi-minimal, whose CA bundle is where the data plane looks; no conformance test covers `System`, so check it once on your cluster.
- It applies to HTTPRoute rules and their request mirrors. TLSRoute is served in Passthrough, and TCPRoute and UDPRoute carry no TLS of portail's: a policy on a Service reached by those alone has no effect and no status.
- Fails closed: with no valid CA, a well-known set other than `System`, a wildcard `subjectAltNames` hostname, or a port with appProtocol `portail.epheo.eu/proxy-v2`, the policy is `Accepted=False` and the backend's share answers 500.
- A certificate failing the check: 502, and no byte of the request is sent.
- Of policies naming one Service and section, the oldest holds it (creationTimestamp, then namespace and name); the others are `Accepted=False`, reason `Conflicted`.
- Status: one ancestor per Gateway routing to the Service, with `Accepted` and `ResolvedRefs`.
- `appProtocol: https` without a policy is TLS without a check, as before; the controller warns once per backend.
- The controller reads ConfigMaps cluster-wide, as it reads Secrets: by metadata only, and the data of those a policy names.

### Edge mode

One public address in front of many Gateways: an edge Gateway takes every connection and hands each to the Gateway serving its hostname, over a transit network only platform pods join.

```yaml
# The edge, in a platform namespace: transit only to dial out on.
apiVersion: portail.epheo.eu/v1alpha1
kind: GatewayParameters
metadata: {name: edge, namespace: portail-edge}
spec:
  service: {type: LoadBalancer}   # networks default it to None
  networks:
  - {name: transit, listeners: false}
---
apiVersion: gateway.networking.k8s.io/v1
kind: Gateway
metadata: {name: edge, namespace: portail-edge}
spec:
  gatewayClassName: portail
  infrastructure:
    parametersRef: {group: portail.epheo.eu, kind: GatewayParameters, name: edge}
  listeners:
  - {name: tls, protocol: TLS, port: 443, tls: {mode: Passthrough}}
  - {name: http, protocol: HTTP, port: 80}
---
# Each project Gateway, listening on transit, trusting the edge.
apiVersion: portail.epheo.eu/v1alpha1
kind: GatewayParameters
metadata: {name: publish, namespace: p-publish}
spec:
  proxyProtocol:
    trustedSources:
    - gateway: {namespace: portail-edge, name: edge}
---
apiVersion: gateway.networking.k8s.io/v1
kind: Gateway
metadata: {name: publish, namespace: p-publish}
spec:
  gatewayClassName: portail
  infrastructure:
    parametersRef: {group: portail.epheo.eu, kind: GatewayParameters, name: publish}
  addresses:
  - {type: portail.epheo.eu/Network, value: transit}
  listeners:
  - {name: https, protocol: HTTPS, port: 443, hostname: "*.p.apps.example.com", tls: {certificateRefs: [{name: p-tls}]}}
  - {name: http, protocol: HTTP, port: 80, hostname: "*.p.apps.example.com"}
---
# The edge's routes name the project Gateway; a grant in its namespace allows it.
apiVersion: gateway.networking.k8s.io/v1
kind: TLSRoute
metadata: {name: p, namespace: portail-edge}
spec:
  parentRefs: [{name: edge, sectionName: tls}]
  hostnames: ["*.p.apps.example.com"]
  rules:
  - backendRefs: [{group: gateway.networking.k8s.io, kind: Gateway, name: publish, namespace: p-publish, port: 443}]
---
apiVersion: gateway.networking.k8s.io/v1
kind: HTTPRoute
metadata: {name: p, namespace: portail-edge}
spec:
  parentRefs: [{name: edge, sectionName: http}]
  hostnames: ["*.p.apps.example.com"]
  rules:
  - backendRefs: [{group: gateway.networking.k8s.io, kind: Gateway, name: publish, namespace: p-publish, port: 80}]
---
apiVersion: gateway.networking.k8s.io/v1beta1
kind: ReferenceGrant
metadata: {name: edge, namespace: p-publish}
spec:
  from:
  - {group: gateway.networking.k8s.io, kind: TLSRoute, namespace: portail-edge}
  - {group: gateway.networking.k8s.io, kind: HTTPRoute, namespace: portail-edge}
  to:
  - {group: gateway.networking.k8s.io, kind: Gateway, name: publish}
```

- HTTPS passes through the edge by SNI and terminates at the project Gateway, with its own certificate; HTTP goes by Host.
- The project Gateway sees each client, from the header the edge sends, in `X-Forwarded-For`, access logs and rate limits.
- The edge's public side: a LoadBalancer Service, set explicitly; or an `IPAddress` local to the pod (such as on a localnet network) with `service.type: None`.
- Its listeners bind every local IP but its transit one: nothing listens on transit.
- Project Gateways keep transit as a Network address: they listen there.
- Behind a LoadBalancer, keeping the client's address up to the edge needs `externalTrafficPolicy: Local` on its Service, which GatewayParameters cannot set yet.

Requirements:

- The transit network has subnets (IPAM on): OVN-Kubernetes then pins each pod's IP as well as its MAC.
- Only platform namespaces attach it: the edge's and the project Gateways'. Nothing a tenant runs.
- Tenants cannot create or replace NetworkAttachmentDefinitions. A shared network is matched by name: each Gateway reads the NetworkAttachmentDefinition of that name in its own namespace.
- A MultiNetworkPolicy on transit admits ingress to the project Gateways only from the edge's pods. Denying transit ingress to the edge too is defense in depth: nothing listens there.
- Beside it, `serviceEndpointsOnAttachedNetworks: Refused` keeps a tenant's Service from pointing a project Gateway at transit: defense in depth, as the MultiNetworkPolicy already fences the targets.
- `trustedSources` names the edge Gateway, never the transit CIDR.

The lapse window:

- A project Gateway trusts the addresses the edge's live instances report.
- A data plane reports leaving on SIGTERM: it stops being trusted at once, and every Gateway trusting it is reconciled.
- An instance that stops without that report stays trusted until it lapses, two holds (60s) after its last report.
- Within that window transit IPAM may hand its address to another transit pod. Only platform pods attach to transit, so that pod is a project Gateway's data plane, trusted as the edge for the window: it could name any client.
- That is why transit stays platform-only.
- OVN-Kubernetes hands an address on only once the pod holding it is gone, so the window needs a force delete (grace 0) or a leave report that never reached the controller.
- Each time a truster is reconciled, an address another Gateway's live instance reports is left out, whatever the edge reported last.
- The new holder's own report does not reconcile the truster: it stays trusted until the truster's next pass. The MultiNetworkPolicy admitting only the edge's pods to a project Gateway holds meanwhile.

Controller restarts and failovers:

- A new leader starts with no snapshot and no report: it has not heard from any data plane yet.
- For one hold after it takes the lead, a Gateway backend or trusted Gateway that spec still allows but that the controller has not heard from is marked pending, not left out.
- A data plane keeps what it last served for a pending item, for one hold from when it first saw it pending, then drops it. Further pending snapshots, reconnects and leaders never extend that.
- It keeps it only for the same Gateway: a Gateway deleted and recreated under the same name in the meantime has another uid, and gets nothing of the old one's.
- It keeps it only while fresh: sent, or confirmed unchanged, by a controller within two holds. Applying it again on its own (a rebind) does not count. A data plane cut off longer keeps nothing.
- What spec dropped is never pending: a removed `trustedSources` entry, a deleted backendRef or target Gateway, a revoked ReferenceGrant apply at once.
- After the window nothing is pending: an unheard Gateway backend answers 503, an unheard Gateway is trusted nowhere.
- A data plane that restarts keeps nothing: it fails closed until its Gateway's named Gateways report.

## Primary UDN

On OVN-Kubernetes, a pod in a namespace with a Primary User Defined Network reaches the apiserver and DNS on the default network, and nothing else: its data plane cannot dial the controller Service.
GatewayParameters `controllerTransport: APIServerProxy` makes it poll through the apiserver's service proxy:

```
POST https://kubernetes.default.svc/api/v1/namespaces/portail-system/services/https:portail-controller:9443/proxy/v1/sync/<ns>/<name>
```

Use it only for pods that cannot reach the controller Service: Direct is one hop shorter and holds no API token.

RBAC: add `deploy/components/apiserver-proxy` to your kustomization of `deploy/install`, with a RoleBinding of its Role to each such Gateway's ServiceAccount, `portail-<gateway>` in the Gateway's namespace:

```yaml
# kustomization.yaml
apiVersion: kustomize.config.k8s.io/v1beta1
kind: Kustomization
resources:
- https://github.com/epheo/portail//deploy/install?ref=vX.Y.Z
- rolebinding.yaml
components:
- https://github.com/epheo/portail//deploy/components/apiserver-proxy?ref=vX.Y.Z
```

```yaml
# rolebinding.yaml
apiVersion: rbac.authorization.k8s.io/v1
kind: RoleBinding
metadata:
  name: portail-controller-proxy
  namespace: portail-system
roleRef:
  apiGroup: rbac.authorization.k8s.io
  kind: Role
  name: portail-controller-proxy
subjects:          # one per Gateway polling through the apiserver
- kind: ServiceAccount
  name: portail-svc-gw
  namespace: demo-primary
```

- The Role grants `services/proxy` on `https:portail-controller:9443`, verb `create` (a POST): nothing else, and only on that Service port.
- Without the binding the data plane logs `apiserver answered 403 Forbidden ... configuration error`, backs off and keeps polling; nothing it serves changes.

The pod gets:

- `--transport apiserver-proxy`;
- a second projected volume at `/var/run/secrets/portail.epheo.eu/apiserver`: a token of the API audience, one hour, rotated by kubelet, and `kube-root-ca.crt`;
- still `automountServiceAccountToken: false`: the API token is opt-in per Gateway.

The API token is good for whatever the ServiceAccount may do, not only the proxy call: its groups' bindings come with it, `system:serviceaccounts`, `system:serviceaccounts:<namespace>` and `system:authenticated`, and on OpenShift what those are bound to, such as `basic-user` and `system:image-puller`.

An Unmanaged data plane does the same by hand: `--transport apiserver-proxy`, and the two files at the `--apiserver-token-file` and `--apiserver-ca-file` paths ([configuration](configuration.md#portail-dataplane)).

Trust:

- The data plane's TLS ends at the apiserver, verified against `kube-root-ca.crt` as `kubernetes.default.svc`; the apiserver dials the controller without verifying it.
- So the data plane takes an answer only when the controller signed it for that poll (see [Security](#security)): whoever may edit the controller Service or its endpoints can neither forge a configuration nor replay an older one.
- The controller authenticates the data plane as on Direct: a TokenReview of its controller token, carried in `X-Portail-Token` since the apiserver takes `Authorization` for its own hop.
- Trust boundary: whoever can modify the controller Service or its EndpointSlices, and run a pod in the controller namespace, receives the proxied data planes' controller tokens, which the apiserver forwards to the endpoint it picks. That access is admin of the controller namespace, which reads the CA Secret anyway.
- Follow-up: end-to-end TLS through an HTTP Upgrade tunnel across the apiserver would close that.

Scale:

- On OVN-Kubernetes every proxied poll reaches the controller from an apiserver node's management address (`ovn-k8s-mp0`), not from the pod.
- A held poll counts against its Gateway, not that address: each is sure of `--sync-gateway-polls` (default 8), and more come out of a reserve of 256 all share, first come. One namespace's data planes can take the reserve, and another's share only once 1024 polls are held in all.
- Past both, a poll gets 503: a new pod does not turn ready, a running one serves its last configuration. Set the flag to the most pods an autoscaled Gateway may have, plus one for a rollout. It is every Gateway's share: 768 divided by it is how many full ones fit beside the reserve.
- Held polls still take the controller's 1024 connections: 96 Gateways at their share and the reserve fill it. Whoever creates Gateways bounds that.
- A token is checked against the cluster's issuer keys before any review, and reviewed from its ServiceAccount's budget, not that address's: a forged one costs no review, and one namespace's flood never delays another Gateway's first poll.
- Without the keys, reviews of new tokens are shared per address, two at once and five a second: a poll over that share gets a 503 and retries.
- Each data plane holds one request open on the apiserver, answered within the 30s hold and sent again.
- The apiserver counts proxy requests as long-running: no request timeout cuts the hold.
- Fine for tens to low hundreds of Gateways; past that, give the pods a route to the controller Service and use Direct.
- With two controller replicas the apiserver picks an endpoint per request; a standby's answer is retried within a second.

See `examples/kubernetes/primary-udn/`.

## Unmanaged Gateways

`provisioning: Unmanaged`: the controller creates and deletes nothing; it serves the configuration and writes status.
The pods are yours: hostNetwork, a DaemonSet, init containers, an SCC.
They must run as ServiceAccount `portail-<gateway>` in the Gateway's namespace, with a projected token of audience `portail-controller.<controller namespace>.svc` and the controller CA.
They bind the published ports: the pods' owner adds `NET_BIND_SERVICE` or other privileges.
Any number of pods may serve the Gateway; each reports, and `Programmed` needs one live pod at the current configuration.

See `examples/kubernetes/unmanaged/`.

## Failure behavior

Controller down:

- Running data planes keep serving their configuration from memory: listeners, routes, certificates, rate limits.
- They keep re-resolving backends: pod churn is still followed.
- Route and certificate changes wait for the controller; `portail_config_age_seconds` grows and `portail_controller_connected` is `0`.
- A data-plane pod that starts meanwhile stays NotReady until the controller answers.

Data plane stopping (SIGTERM):

- It reports leaving at once, keeps serving and `/readyz` at 200 for `--shutdown-delay` (5s), then drains for up to 30s.
- A terminating pod stays a serving endpoint: kube-proxy uses it while no ready one exists.
- With `Recreate` (static IPs) the delay is 0: no other endpoint takes over.
- On OVN-Kubernetes some established connections to a pod are reset as soon as it turns terminating, while it still serves: a rollout of a one-replica Gateway can cost a few requests (measured: 1 in 60 on OpenShift 4.22). Two replicas avoid it for scale changes but not for rollouts.

Data plane gone without a goodbye: it counts as live for 60s after its last report (two holds of 30s); then, with no other live data plane at the current configuration, the Gateway turns `Programmed=False`, reason `Pending`.

Gateway deleted, or its class naming another controller: its data planes close their listeners, turn NotReady and keep polling.
A deleted GatewayClass changes nothing until it returns.

Controller failover: data planes reconnect to the new leader within a retry; an unchanged configuration is not re-applied.

## Security

- Data planes authenticate with projected ServiceAccount tokens of the controller audience.
- The controller verifies each token against the cluster's ServiceAccount issuer keys (`/.well-known/openid-configuration`, `/openid/v1/jwks`): signature, issuer, audience, expiry and pod binding. A forged one is refused before any TokenReview.
- A TokenReview then says whether the token's pod still runs. It is budgeted per ServiceAccount, one per Gateway; while that budget or the shared pool is busy, the signature serves a Managed Gateway's token until its next poll, so no namespace delays another's configuration.
- An unknown key id reads the keys again at most every 30s: a rotation is seen, a forged id costs one read per period.
- Without the keys (discovery off, or no RBAC on its URLs) tokens go to TokenReview unverified, budgeted per address, and each GatewayClass says so.
- Each GatewayClass carries `portail.epheo.eu/GatewaysIsolated`: `True` while one namespace's data planes cannot delay another Gateway's configuration (tokens verified locally, and a share of held polls for each: pods past `--sync-gateway-polls` are not covered, nor any once 1024 polls are held), `False` with why otherwise.
- A Gateway's configuration goes only to its own ServiceAccount, `portail-<gateway>` in its namespace: the trust boundary is the namespace.
- Its own by uid, not only by name: a Gateway deleted and recreated under its name gets a new ServiceAccount, and the old one's pods never receive the new one's configuration, TLS keys included.
- The cache of ServiceAccounts the controller provisioned decides first, whatever the parameters say: one labeled this install's and controlled by the Gateway is compared by uid on every request, before any review and over a cached verdict. One still controlled by a deleted Gateway of that name, or none for a Managed Gateway: refused, `portail_sync_auth_rejected_total{stage="serviceaccount"}`.
- Parameters that fail with none labeled are refused too: whether the last valid ones said Unmanaged is not kept.
- Unmanaged, with none labeled: the ServiceAccount is its owner's, which the controller does not watch. Its tokens are served on a TokenReview only: a busy pool answers 503 and a failed review 503, where a Managed one is served on its signature or a stale verdict. A deleted ServiceAccount's token can still serve on a verdict taken before, for one hold at most.
- Backends and trust resolve only from instances serving the current Gateway's configuration: a Gateway recreated under its name forgets what the previous one's instances reported.
- The data-plane pods mount no API token, and the API server refuses the controller-audience one.
- The controller serves TLS from a CA it generates once, kept in Secret `portail-controller-ca` and published in ConfigMap `portail-controller-ca` (key `ca.crt`).
- A data plane dialing the controller speaks TLS 1.3 only; the sync endpoint takes TLS 1.2 too, which an apiserver on an older Go FIPS stack proxies polls with.
- The controller signs every answer that steers a data plane with its serving key, never the CA's, over a nonce the data plane draws for each poll: a snapshot, "Gateway gone", "unchanged" (only over the version it serves, when the poll has it), "pending" (no snapshot yet) and "leave" (to a leaving poll). A data plane takes an answer only when the signing certificate chains to the controller CA, is a serving certificate for the controller Service, valid now, and the signature covers this poll's nonce and the body; a "gone" answer must also name its Gateway. Only "unchanged" and a snapshot confirm a configuration current.
- An answer that fails, or a body over 64 MiB, changes nothing served: the data plane counts the controller as disconnected, backs off, and its reports carry why as an apply error until the controller answers again.
- CA rotation: delete the Secret, restart the controller; every Managed data plane rolls.
- RBAC cannot narrow Secret reads to the TLS Secrets Gateways reference: the controller reads Secrets cluster-wide, and nothing else does.
- ExternalName backends are refused unless the Gateway's GatewayParameters set `externalNameBackends: Allowed`: whoever writes the Service picks the name the Gateway dials, another namespace's Service or the API server included, from wherever the Gateway's pods sit (CVE-2021-25740). The Gateway API asks implementations not to support them.
- A Service backend's address inside a network the Gateway attaches is refused unless its GatewayParameters set `serviceEndpointsOnAttachedNetworks: Allowed`, and an address that is the pod's own (loopback, link-local, unspecified, broadcast, multicast) is refused always: whoever writes Endpoints or an ExternalName picks the addresses a name answers with ([Service backends on attached networks](#service-backends-on-attached-networks)).
- A Gateway's ServiceAccount can be used by any pod its namespace's admin starts, each with a valid token. Its data planes hold `--sync-gateway-polls` polls and what is left of a shared reserve of 256, uncounted against their address, so such pods take the reserve from others, and a share only once shares and reserve pass the controller's 1024 connections.

## Container Image

```
ghcr.io/epheo/portail:X.Y.Z
```

Tags:

- `X.Y.Z` and `X.Y`: releases; `latest` is the last release.
- `main` and `sha-<commit>`: every commit on main, between releases.

A controller renders Managed data planes with the image it was published as: `:X.Y.Z` for a release, `:sha-<commit>` for main.
A local build renders `ghcr.io/epheo/portail:<its version>`; build with `--build-arg PORTAIL_IMAGE=<reference>` to name another.

A release is a `vX.Y.Z` tag on main, made after `scripts/release.sh X.Y.Z` set the versions in a merged commit.

Build from source (compiles inside the build stage):

```bash
podman build -t ghcr.io/epheo/portail:latest -f Containerfile .
```

Or package a host build:

```bash
cargo build --release
podman build --build-arg PREBUILT=1 -t ghcr.io/epheo/portail:latest -f Containerfile .
```

## Probes and Metrics

Both modes serve a plain-HTTP admin endpoint on `--readiness-port` (default `19099`):

- `/livez`: `200` once the process is up. Liveness only: should this process be restarted.
- `/readyz`: the controller once its caches synced and its CA loaded; a data plane once it has a route table and every listener of its configuration is bound.
- `/metrics`: Prometheus text format.

Managed data planes start and stay live on `/livez` (startupProbe and livenessProbe) and take traffic on `/readyz`: a pod started while the controller is down stays NotReady until it answers, instead of being restarted in a loop.

Probe the pod IP, never a Gateway VIP: a VIP has no delivery guarantee to this pod and turns a neighbor's outage into your restart loop.
Managed data planes run with `--admin-address=$(POD_IP)`, so a Gateway VIP or Multus interface does not expose `/metrics` (see [configuration](configuration.md#admin-endpoint)).

## Multi-Network Routing

A Gateway with a `portail.epheo.eu/Network` address puts its data plane on that network through Multus and binds the pod's IP there.
GatewayParameters `networks` attach more networks, for the backend side.
Traffic crossing between networks goes through portail, which applies Gateway API routing rules (HTTPRoute, TCPRoute, UDPRoute).

- The controller reads the network's NetworkAttachmentDefinition; the data plane binds its interface IP within that subnet.
- A NetworkAttachmentDefinition that cannot be read keeps its last subnet; one never read keeps the Gateway's previous configuration.

For pure L3 connectivity between subnets (high throughput, ICMP, no L7 policy), use OVN or iptables.
portail complements L3 infrastructure as the L4-L7 policy layer.

See `examples/kubernetes/multi-network/`.

## OpenShift

- `restricted-v2` admits the controller and Managed data planes, including the `NET_BIND_SERVICE` add and the projected token.
- hostNetwork, `NET_ADMIN` init containers and other privileges are for Unmanaged pods, with an SCC the cluster admin grants to their ServiceAccount.

## Verifying

```bash
# GatewayClass accepted, with the features portail supports
kubectl get gatewayclass portail -o jsonpath='{.status.conditions[?(@.type=="Accepted")].status} {.status.supportedFeatures[*].name}{"\n"}'

# Gateway status: Accepted and Programmed True
kubectl get gateway my-gateway -o yaml

# Its data plane
kubectl get deploy,svc,pdb,sa -l portail.epheo.eu/gateway=my-gateway
```

- The controller leader writes every status, as field manager `portail-controller`.
- It writes only the status that differs from what the API server holds, so a wiped or outdated status is rewritten on the next pass.
- A route or RateLimitPolicy that stops naming a Gateway loses portail's status entry for that Gateway.
- A listener a data plane cannot bind reports `Programmed=False`, reason `Pending`, with the error, and the Gateway `Programmed=False`, reason `Invalid`; `Pending` too until a data plane applied the Gateway's current configuration.
- Listeners sharing a port and protocol conflict unless their hostnames differ.
- A UDP listener shares its port with a TCP, HTTP, HTTPS or TLS one; two UDP listeners on one port conflict.
- A Gateway with some listeners rejected stays `Accepted=True` with reason `ListenersNotValid`.
- `attachedRoutes` counts every route attached to the listener, accepted or not.

## Uninstall

Delete the Gateways of class `portail` first: their data planes go with them, and the controller removes its route status entries.

```bash
kubectl get gateways -A -o jsonpath='{range .items[?(@.spec.gatewayClassName=="portail")]}{.metadata.namespace} {.metadata.name}{"\n"}{end}' |
    while read -r ns name; do kubectl -n "$ns" delete gateway "$name"; done
kubectl delete -k "https://github.com/epheo/portail//deploy/install?ref=vX.Y.Z"
```

Deleting the CRDs deletes every GatewayParameters and RateLimitPolicy.
